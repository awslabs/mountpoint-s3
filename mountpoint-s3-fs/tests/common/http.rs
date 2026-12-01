//! Test helpers that run a local HTTPS server and an HTTP proxy, which tests use to check the
//! connections that Mountpoint's clients make.
//!
//! The server and the proxy listen on 127.0.0.1. Tests that set environment variables run in forked
//! processes. They bind their listeners with [bind_local] before they start a Tokio runtime, so that
//! they set the environment while no other thread is running.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use http_body_util::Full;
use hyper::body::{Bytes, Incoming};
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, Issuer, KeyPair};
use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::TlsAcceptor;

/// A `ListObjectsV2` response for an empty bucket.
pub const LIST_OBJECTS_RESPONSE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
    <Name>amzn-s3-demo-bucket</Name>
    <Prefix></Prefix>
    <KeyCount>0</KeyCount>
    <MaxKeys>1000</MaxKeys>
    <IsTruncated>false</IsTruncated>
</ListBucketResult>"#;

/// Bind a listener on a free port of 127.0.0.1.
pub fn bind_local() -> (std::net::TcpListener, SocketAddr) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.set_nonblocking(true).expect("non-blocking listener");
    let addr = listener.local_addr().expect("local address");
    (listener, addr)
}

/// Remove the proxy environment variables.
///
/// # Safety
/// Only call this from a forked process, while no other thread is running.
pub unsafe fn remove_proxy_variables() {
    for var in [
        "HTTPS_PROXY",
        "HTTP_PROXY",
        "ALL_PROXY",
        "NO_PROXY",
        "https_proxy",
        "http_proxy",
        "all_proxy",
        "no_proxy",
    ] {
        // SAFETY: guaranteed by the caller.
        unsafe { std::env::remove_var(var) };
    }
}

/// A test certificate authority with a server certificate that it signed for `localhost` and
/// `127.0.0.1`.
pub struct TestPki {
    ca_pem: String,
    server_cert_pem: String,
    server_key_pem: String,
}

impl TestPki {
    pub fn generate() -> Self {
        let (ca_pem, issuer) = generate_ca("Mountpoint test CA");
        let server_key = KeyPair::generate().expect("server key");
        let mut server_params =
            CertificateParams::new(vec!["localhost".to_owned(), "127.0.0.1".to_owned()]).expect("server params");
        server_params
            .distinguished_name
            .push(DnType::CommonName, "Mountpoint test server");
        let server_cert = server_params.signed_by(&server_key, &issuer).expect("sign server");
        Self {
            ca_pem,
            server_cert_pem: server_cert.pem(),
            server_key_pem: server_key.serialize_pem(),
        }
    }

    /// Write the CA certificate to a CA bundle in `dir` and return the bundle's path.
    pub fn write_ca_bundle(&self, dir: &Path) -> PathBuf {
        let path = dir.join("ca.pem");
        std::fs::write(&path, &self.ca_pem).expect("write CA bundle");
        path
    }

    fn tls_acceptor(&self) -> TlsAcceptor {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let cert = CertificateDer::from_pem_slice(self.server_cert_pem.as_bytes()).expect("server certificate");
        let key = PrivateKeyDer::from_pem_slice(self.server_key_pem.as_bytes()).expect("server key");
        let config = ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert], key)
            .expect("server TLS config");
        TlsAcceptor::from(Arc::new(config))
    }
}

/// The PEM certificate of a new certificate authority, which signed nothing.
pub fn generate_unrelated_ca_pem() -> String {
    generate_ca("Mountpoint unrelated test CA").0
}

fn generate_ca(name: &str) -> (String, Issuer<'static, KeyPair>) {
    let mut params = CertificateParams::new(Vec::<String>::new()).expect("CA params");
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.distinguished_name.push(DnType::CommonName, name);
    let key = KeyPair::generate().expect("CA key");
    let cert = params.self_signed(&key).expect("sign CA");
    (cert.pem(), Issuer::new(params, key))
}

/// The requests received by a server started with [start_https_server].
#[derive(Clone, Default)]
pub struct RequestCount(Arc<AtomicUsize>);

impl RequestCount {
    pub fn get(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

/// Start an HTTPS server on `listener`, with the server certificate of `pki`, that answers every
/// request with `200 OK` and `body`.
pub fn start_https_server(listener: std::net::TcpListener, pki: &TestPki, body: impl Into<Bytes>) -> RequestCount {
    let listener = TcpListener::from_std(listener).expect("listener");
    let tls = pki.tls_acceptor();
    let body = body.into();
    let requests = RequestCount::default();
    let count = requests.clone();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (tls, count, body) = (tls.clone(), count.clone(), body.clone());
            tokio::spawn(async move {
                if let Ok(stream) = tls.accept(stream).await {
                    serve_connection(stream, count, body).await;
                }
            });
        }
    });
    requests
}

async fn serve_connection<S>(stream: S, count: RequestCount, body: Bytes)
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let service = service_fn(move |_: Request<Incoming>| {
        count.0.fetch_add(1, Ordering::SeqCst);
        let body = body.clone();
        async move { Ok::<_, std::convert::Infallible>(Response::new(Full::new(body))) }
    });
    let _ = hyper::server::conn::http1::Builder::new()
        .serve_connection(TokioIo::new(stream), service)
        .await;
}

/// An HTTP proxy that records the target of the first request on each connection:
/// `CONNECT <host>:<port>` for a tunnel, or `<method> <absolute URL>` for a plain HTTP request. It
/// opens the tunnels and forwards the plain HTTP requests.
pub struct RecordingProxy {
    targets: Arc<Mutex<Vec<String>>>,
}

impl RecordingProxy {
    pub fn start(listener: std::net::TcpListener) -> Self {
        let listener = TcpListener::from_std(listener).expect("listener");
        let targets = Arc::new(Mutex::new(Vec::new()));
        let recorded = targets.clone();
        tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                let recorded = recorded.clone();
                tokio::spawn(async move {
                    let _ = proxy_connection(client, recorded).await;
                });
            }
        });
        Self { targets }
    }

    /// The targets of the first requests on the connections so far, in order.
    pub fn targets(&self) -> Vec<String> {
        self.targets.lock().unwrap().clone()
    }
}

/// Read the first request on a connection to the proxy and record its target. Then relay the rest of
/// the connection to that target.
async fn proxy_connection(mut client: TcpStream, targets: Arc<Mutex<Vec<String>>>) -> std::io::Result<()> {
    // Read the request head one byte at a time, so that nothing after it is consumed.
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0u8];
        if client.read(&mut byte).await? == 0 {
            return Ok(());
        }
        head.push(byte[0]);
    }
    let head = String::from_utf8_lossy(&head).into_owned();
    let (request_line, rest) = head.split_once("\r\n").expect("request line");
    let mut parts = request_line.split(' ');
    let (method, target, version) = (
        parts.next().expect("method"),
        parts.next().expect("target"),
        parts.next().expect("version"),
    );
    targets.lock().unwrap().push(format!("{method} {target}"));

    let mut upstream = if method == "CONNECT" {
        let upstream = TcpStream::connect(target).await?;
        client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n").await?;
        upstream
    } else {
        // Forward the request to its origin, with the request target in origin form.
        let url = target.strip_prefix("http://").expect("absolute http URL");
        let (authority, path) = url.split_once('/').unwrap_or((url, ""));
        let mut upstream = TcpStream::connect(authority).await?;
        upstream
            .write_all(format!("{method} /{path} {version}\r\n{rest}").as_bytes())
            .await?;
        upstream
    };
    tokio::io::copy_bidirectional(&mut client, &mut upstream).await?;
    Ok(())
}
