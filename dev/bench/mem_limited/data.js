window.BENCHMARK_DATA = {
  "lastUpdate": 1798650404796,
  "repoUrl": "https://github.com/awslabs/mountpoint-s3",
  "entries": {
    "Throughput Benchmark (S3 Standard, Memory-Limited)": [
      {
        "commit": {
          "author": {
            "email": "20302932+yerzhan7@users.noreply.github.com",
            "name": "Yerzhan Mazhkenov",
            "username": "yerzhan7"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d1045f2aa9bef19903219296b71775ac3ebd568a",
          "message": "Update CRT submodules to latest releases and pin the default credentials chain (#2049)\n\nUpdate the CRT submodules to the latest releases:\n\n* `aws-c-auth` `v1.0.3` -> `v1.1.0`\n* `aws-c-http` `v1.1.1` -> `v1.3.0`\n* `aws-c-io` `v1.1.1` -> `v1.1.2`\n* `aws-lc` `v5.12.0` -> `v5.15.0`\n* `s2n-tls` `v1.7.13` -> `v1.7.14`\n\nAll other submodules are already at their latest release.\n\nThe new `aws-c-auth` adds an option to pin the default credentials\nprovider chain to the first provider that returns credentials\n(awslabs/aws-c-auth#317). This PR exposes it in `mountpoint-s3-crt` as\n`CredentialsProviderChainDefaultOptions::pin_credential_provider`, and\n`S3CrtClient` always sets it for `S3ClientAuthConfig::Default`.\n\n### Does this change impact existing behavior?\n\nNo breaking changes for Mountpoint users. Changes in behavior:\n- Mountpoint no longer switches to a different AWS credentials source\nwhen the one it is using fails to refresh credentials. Requests that\nneed new credentials fail until that source recovers.\n\nThe compressed `mountpoint-s3-crt-sys` crate is 9.55MiB, within the\n10MiB crates.io limit.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nYes. \n\n<details>\n  <summary>Full CRT changelog:</summary>\n\n```\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-auth 6f9496f2f..cf69fb7ed:\n  > chore(release): minor-update to VERSION - 1.1.0\n  > Fix a crash triggered by failure to fully construct an IMDS client (#316)\n  > Add optional sticky provider chain (#317)\n  > Actually use the tls context in the imds client if appropriate (#313)\n  > chore(release): patch-update to VERSION - 1.0.4\n  > Preserve and use the sign-in region in the login token (#308)\n  > updating macos runner (#310)\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-http d19eabf4c..f97e6cfeb:\n  > chore(release): minor-update to VERSION - 1.3.0\n  > feat: stream acquision timeout (#597)\n  > HTTP/2 stream manager updates (#596)\n  > chore(release): minor-update to VERSION - 1.2.0\n  > Stream manager config (#595)\n  > Reject duplicate Content-Length header in h1_encoder (#571)\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-io cbc368573..eac372568:\n  > chore(release): patch-update to VERSION - 1.1.2\n  > Add a static default event loop group with a loop cap (#861)\n  > updating macos runner (#859)\n  > [s2n_tls] Fix const ALPN buffers (#856)\n  > Fix epoll event loop delays tasks after device suspend  (#840)\nSubmodule mountpoint-s3-crt-sys/crt/aws-lc cd481c207..4378134b6:\n  > Prepare v5.15.0 (#3805)\n  > ci: bump xwin to 0.10.0 to fix cross-clang-cl-ninja toolchain setup (#3789)\n  > Add OPENSSL_cpuid_setup for aarch64 QNX (#3780)\n  > delocate: handle .set aliases inside relro sections (#3681)\n  > Test that RSA_X931_PADDING is rejected (#3778)\n  > fix(evp): Preserve zero-length update behavior (#3771)\n  > Bump AWSLC_API_VERSION to 38 (#3786)\n  > test(tool-openssl): Verify x509 serial persistence (#3745)\n  > Rename SHAKE128_Init_x4, expose batched SHAKE256 and add into MLDSA (#2917)\n  > Enforce CN name constraints for boundary hyphens and trailing dots (#3708)\n  > Mark FIPS 1.x branches as no longer actively maintained (#3776)\n  > Use macos-latest for aws-lc-rs iOS CI (#3774)\n  > Reject ChaCha20-Poly1305 counter wrap in EVP_CIPHER (#3722)\n  > fix(tool-openssl): Accept trusted CA certificates (#3760)\n  > Gate Neoverse x4 Keccak dispatch on runtime SHA3 support (#3720)\n  >  Isolate fork-PR fuzz storage from trusted builds (#3580)\n  > Reject a zero modulus in RSA_verify_PKCS1_PSS_mgf1 (#3706)\n  > CI: move image promotion to a dedicated role and remove image writes from the shared runner role (#3573)\n  > Add overflow checks to a2i/PEM/name/TXT_DB parsers (#3673)\n  > Exclude generated obj_dat.h from clang-tidy review (#3757)\n  > Prepare v5.14.0 (#3758)\n  > Separate VM setup from the tests in BSD CI so infra flakes do not alarm (#3752)\n  > Match OpenSSL s_client cipher parsing (#3756)\n  > ci: drop SM4 hunk from tpm2-tss integration patch (#3755)\n  > Fix libwebsockets v5.1.0 integration tests (#3750)\n  > Make SSL_set_SSL_CTX apply the new context's cipher suites and verify sigalgs (#3633)\n  > Fix flaky pkeyutl decryption failure test (#3748)\n  > Freeze mainline ABI against AWS-LC-FIPS 5 until 6.0.0 (#3667)\n  > Restrict permissions on secret files written by the CLI tools (#3577)\n  > cmake: set Win7 target for old mingw-w64 gcc only (#3660)\n  > Fix Ubuntu 26.04 integration test failures (#3747)\n  > Cleanse ML-DSA SHAKE contexts on release (#3737)\n  > fix(console): pass correct buffer size to WideCharToMultiByte (#3641)\n  > Prepare v5.13.0 (#3749)\n  > Pin RFC 6125 CN-fallback behavior for duplicate SANs (#3668)\n  > Harden ACVP large-data hash handling (#3628)\n  > Validate Ed25519 inputs in ACVP modulewrapper (#3626)\n  > Add raw ChaCha20 EVP_CIPHER (EVP_chacha20) (#3704)\n  > Reject repeated AES-CCM encryption updates (#3721)\n  > Retry BSD CI package installs to tolerate transient mirror errors (#3736)\n  > feat(tool-openssl): Add digest selection to x509 signing (#3710)\n  > Validate SHAKE output lengths in ACVP tooling (#3718)\n  > Clear unreported bytes written on early data reject (#3581)\n  > Zeroise on Windows for all build mode types (#3684)\n  > aws-lc-provider Refactors (#3694)\n  > Reject critical CRL distribution points when CRL checking is disabled (#3652)\n  > Preserve the TLS 1.3 cipher policy when a cipher setter fails (#3638)\n  > Fix use-after-free in copied AES key-wrap contexts (#3711)\n  > feat(tool-openssl): Accept x509 -CAcreateserial for OpenSSL compatiility (#3709)\n  > Return the default section from NCONF_get_section(conf, NULL) (#3732)\n  > Update security.md (#3734)\n  > For distrusted SPKIs, change error code to rejected (#3733)\n  > Don't crash on deep copy error in EC_GROUP_new and fix wrong time zone offset calculation (#3731)\n  > test(tool-openssl): Cover dgst -r -binary precedence and clean up temp dir (#3729)\n  > Normalize trailing dot in email name constraints (#3650)\n  > Validate SHAKE MCT length inputs (#3719)\n  > CI: stop giving containers the Docker socket and PR-run credentials (#3572)\n  > Publish a failure metric from the nightly BSD CI run (#3692)\n  > feat(tool-openssl): Add dgst -r coreutils output flag (#3703)\n  > Fix wrapper escape in tool-openssl rand (#3690)\n  > Apply the name-constraints CN fallback to the end-entity certificate only (#3603)\n  > Harden ChaCha20-Poly1305 EVP_CIPHER state handling (#3644)\n  > Pin MySQL CI to 26.10.0 and sort release tags by version (#3714)\n  > Check for int overflow in ASN1_STRING_print_ex and X509_NAME_print_ex output lengths (#3629)\n  > fix(ssl): check handshake state in ClientHello getters (#3602)\n  > [ci] fix: Make s_client TLS 1.1 integration tests self-contained (#3687)\n  > Make NEON SHA3 assembler probe robust to -march overrides in CFLAGS (#3655)\nSubmodule mountpoint-s3-crt-sys/crt/s2n-tls e7ce83a27..036986196:\n  > fix: suppress clang-tidy warnings for test macros (#6170)\n  > test: compare s2n_psk_parameters fields instead of raw bytes (#6169)\n  > chore: bindings release 0.3.48 (#6168)\n  > perf: reuse hybrid key as standalone classical key share (#6129)\n  > fix: Revert throughput default change (#6167)\n  > ci: add AI security review workflow (#6159)\n  > chore: version bump s2n-tls-metrics-subscriber and s2n-tls-metrics-schema (#6165)\n  > fix: (bindings/rust) use as_mut_ptr for recv buffers passed to C (#6158)\n  > fix: Several github actions updates causing CI failures (#6164)\n  > build(deps): bump cross-platform-actions/action from 1.6.0 to 1.7.0 in /.github/workflows in the all-gha-updates group across 1 directory (#6151)\n  > fix: prevent hostname callback switch when set_config fails (#6144)\n  > fix(bindings): avoid assuming receive buffers are initialized (#6156)\n  > refactor(unit-test): use pipes for synchronization (#6157)\n  > fix: remove SHA-1 signatures from 20261021 security policies (#6153)\n  > ci: add clang-tidy to linting (#6057)\n  > chore: s2n-tls rust bindings release v0.3.47 (#6145)\n  > fix: s2n_set_server_name should clear the previous SNI (#6136)\n  > fix: config build shouldn't reloads system cert after wipe_trust_store (#6134)\n```\n\n</details>\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Yerzhan Mazhkenov <20302932+yerzhan7@users.noreply.github.com>",
          "timestamp": "2026-11-18T16:13:26Z",
          "tree_id": "098127a429b80927540105d719e4f89985feb260",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/d1045f2aa9bef19903219296b71775ac3ebd568a"
        },
        "date": 1795027491136,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1665.1534179687499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1618.35517578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1354.4645507812502,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 7.79365234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 40.7205078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.44091796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 41.14541015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.0541015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 10.9513671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.09892578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.73447265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1018.46494140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 240.121875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 989.33876953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 235.51474609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 571.42119140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 54.38447265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 546.16796875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 511.38291015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 56.02373046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1407.15869140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1109.92236328125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "alexpax@amazon.co.uk",
            "name": "Alessandro Passaro",
            "username": "passaro"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "e04e457a3e0e176a09ef9eb2c9d0daf1b0204037",
          "message": "Bump url from 2.5.8 to 2.5.9 (RUSTSEC-2026-0592) (#2059)\n\nBumps url to 2.5.9 to fix RUSTSEC-2026-0592, which currently fails the\n`cargo deny` advisories check. The update also bumps form_urlencoded\nfrom 1.2.2 to 1.2.3, which url 2.5.9 requires. Cargo.lock only, no code\nchanges.\n\n### Does this change impact existing behavior?\n\nNo.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo, dependency lockfile update only.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-11-23T12:00:47Z",
          "tree_id": "2979d5f00a9d6c25346bf64e3716bac78c517524",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/e04e457a3e0e176a09ef9eb2c9d0daf1b0204037"
        },
        "date": 1795443975781,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1670.846484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1562.0438476562501,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1342.8849609375002,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.74521484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 44.20078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.62060546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.757421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.12724609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 10.936328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.0974609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.04013671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1036.2916015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 237.46884765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1015.21923828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 240.3732421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 645.68203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.1884765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 605.88623046875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 560.39765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 60.5611328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1480.5203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 945.14443359375,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "alexpax@amazon.co.uk",
            "name": "Alessandro Passaro",
            "username": "passaro"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "7c2d63e313f921a90896f560f5af002f7e523e26",
          "message": "Run Mountpoint's S3-semantics tests against a local S3 mock server (#2048)\n\nTests that depend on S3 semantics run against `MockClient`, an in-memory\n`ObjectClient`, so they never exercise the production clients. This\nchange adds a harness to the integration tests of `mountpoint-s3-fs`\nthat runs the production clients against a local `s3-mock-server`, and\nmoves the file system tests in `tests/fs.rs` and the FUSE `_mock` tests\nto it.\n\n### Harness\n\n- `MockServer` (`tests/common/mock_server.rs`) runs the server with one\nin-memory bucket, general purpose or directory. Tests seed and inspect\nthe bucket, count requests and inject faults, and build CRT or SDK\nclients from the configurations it returns. `MockServerGuard` keeps the\nserver running while a component uses it.\n- `s3-mock-server` is a dev-dependency from the new\n`third_party/aws-s3-transfer-manager-rs` submodule, at the transfer\nmanager's 1.0 release (`release-2026-11-18`). Its `s3s` dependency\nbrings in chrono, which is unmaintained, so `deny.toml` ignores that\nadvisory (RUSTSEC-2026-0543). `third_party/UPDATE_SUBMODULES.md`\ndescribes how to update the submodule.\n- `mountpoint-s3-client` gets\n`EndpointConfig::disable_s3express_session_auth`, because the CRT sends\nCreateSession with the bucket only in the host name, which a path-style\nmock server cannot see.\n- `mock_server_session` mounts the file system with the production CRT\nclient against the server, as `s3_session` does against S3.\n\n### Tests moved to the server\n\n- The file system tests in `tests/fs.rs` cover lookups, listings, reads,\nuploads, request counts, archived objects and renames without rename\nsupport. They seed the server with its own `AddObjectRequest`, with the\nsame content and ETags as before.\n- The FUSE tests with a `_mock` suffix, and the other FUSE tests that\nmounted with `mock_session`, now use `mock_server_session` and keep\ntheir names. They include the metrics, manifest, error logger, write\nhandle and direct I/O tests. The reference tests keep using\n`mock_session`.\n- `write_checksums_test` checks exact checksums with HeadObject instead\nof GetObjectAttributes, which the server does not serve.\n`TestClient::head_object` replaces the size, checksum and storage-class\ngetters.\n\nTwo tests needed a different approach:\n\n- `write_too_big_test` checks what happens when a file grows beyond the\nlargest size an atomic upload can write: the write fails with `EFBIG`,\n`fsync` fails with `ENOSPC`, and no object is created. The limit is S3's\n10,000 parts, so with parts of at least 5 MiB the test would have to\nwrite 50 GiB. This change adds a hidden\n`S3FilesystemConfig::max_upload_parts` option for that limit, with S3's\nlimit as the default, and the test sets it to 3 parts of 5 MiB. With\nthat limit, the test also runs against S3.\n- `basic_read_test_mock_large` used to check that each read window\nincrement is aligned to part boundaries. A new unit test of the\nprefetcher's backpressure controller now checks that, so the large read\nruns on the server, and the test sessions lose their\n`fail_on_non_aligned_read_window` option.\n\n### Does this change impact existing behavior?\n\nNo. `max_upload_parts` defaults to S3's limit of 10,000 parts, the value\nMountpoint used before, and Mountpoint's configuration doesn't set it.\n`EndpointConfig::disable_s3express_session_auth` is off by default. The\nrest of the change only modifies tests and documentation.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nChangelog entries, and no version change:\n\n- `mountpoint-s3-client`: an entry for\n`EndpointConfig::disable_s3express_session_auth`. The unreleased 0.24.0\nalready bumps the version.\n- `mountpoint-s3-fs`: an entry for\n`S3FilesystemConfig::max_upload_parts`. The new public field is a\nbreaking change, which the unreleased 0.13.0 already allows.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-11-23T16:14:03Z",
          "tree_id": "050985ecf93ae056fd21b47126606026d05873b7",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/7c2d63e313f921a90896f560f5af002f7e523e26"
        },
        "date": 1795459361536,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1661.08935546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1612.507421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1352.46904296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.03271484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 41.465625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.13671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 41.2400390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 1.86630859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 10.55205078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.01474609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.58828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 955.50625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 237.61484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 964.98662109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 226.17734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 609.63681640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 56.7701171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 510.550390625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 498.15458984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 56.97861328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1562.00791015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 919.310546875,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "e85a6b4a3b7c8c0128bb543c9a95f75205eea000",
          "message": "Bump taiki-e/install-action from 2.90.3 to 2.90.5 (#2058)\n\nBumps\n[taiki-e/install-action](https://github.com/taiki-e/install-action) from\n2.90.3 to 2.90.5.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/taiki-e/install-action/releases\">taiki-e/install-action's\nreleases</a>.</em></p>\n<blockquote>\n<h2>2.90.5</h2>\n<ul>\n<li>\n<p>Update <code>mise@latest</code> to 2026.11.8.</p>\n</li>\n<li>\n<p>Update <code>cargo-nextest@latest</code> to 0.9.152.</p>\n</li>\n</ul>\n<h2>2.90.4</h2>\n<ul>\n<li>\n<p>Update <code>yq@latest</code> to 4.54.3.</p>\n</li>\n<li>\n<p>Update <code>vacuum@latest</code> to 0.40.1.</p>\n</li>\n<li>\n<p>Update <code>uv@latest</code> to 0.13.8.</p>\n</li>\n<li>\n<p>Update <code>typos@latest</code> to 1.52.2.</p>\n</li>\n<li>\n<p>Update <code>tombi@latest</code> to 1.11.2.</p>\n</li>\n<li>\n<p>Update <code>syft@latest</code> to 1.57.1.</p>\n</li>\n<li>\n<p>Update <code>rafn@latest</code> to 0.1.7.</p>\n</li>\n<li>\n<p>Update <code>osv-scanner@latest</code> to 2.7.1.</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.11.7.</p>\n</li>\n<li>\n<p>Update <code>knope@latest</code> to 0.24.0.</p>\n</li>\n<li>\n<p>Update <code>kingfisher@latest</code> to 2.18.1.</p>\n</li>\n<li>\n<p>Update <code>kache@latest</code> to 2.1.1.</p>\n</li>\n<li>\n<p>Update <code>grcov@latest</code> to 0.10.8.</p>\n</li>\n<li>\n<p>Update <code>cargo-shear@latest</code> to 1.14.1.</p>\n</li>\n<li>\n<p>Update <code>cargo-cyclonedx@latest</code> to 0.5.10.</p>\n</li>\n<li>\n<p>Update <code>cargo-binstall@latest</code> to 1.27.0.</p>\n</li>\n<li>\n<p>Update <code>cargo-audit@latest</code> to 0.23.0.</p>\n</li>\n<li>\n<p>Update <code>biome@latest</code> to 2.6.7.</p>\n</li>\n</ul>\n</blockquote>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/ab49d3c64680143e184118bed66a46419fc15519\"><code>ab49d3c</code></a>\nRelease 2.90.5</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/ee9ccb95076769f58ae60ae6817f7155e4755905\"><code>ee9ccb9</code></a>\nUpdate vacuum manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/9be7669a8e379e53956a82c8248fd49d07afd75a\"><code>9be7669</code></a>\nUpdate <code>mise@latest</code> to 2026.11.8</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/73f286eaa96fdb427d632cb39be667db68c7d79b\"><code>73f286e</code></a>\nUpdate <code>cargo-nextest@latest</code> to 0.9.152</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/80e4b21c01cb325be3c56d5e5ddcc92cd4606712\"><code>80e4b21</code></a>\nUpdate cargo-machete manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/4a76afe23f9e08d2d9550fb56e556444e8611d21\"><code>4a76afe</code></a>\nRelease 2.90.4</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/4de5f080085e6d50499669e8a004da1b6c389003\"><code>4de5f08</code></a>\nUpdate <code>yq@latest</code> to 4.54.3</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/465b61da939dc88f7f325f0789d94bd436880a8f\"><code>465b61d</code></a>\nUpdate <code>vacuum@latest</code> to 0.40.1</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/5b316dad542366d3f66fe845efb654d639e2b376\"><code>5b316da</code></a>\nUpdate <code>uv@latest</code> to 0.13.8</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/9fac2d0bccda53d78016e774d21e12241e6e7786\"><code>9fac2d0</code></a>\nUpdate <code>typos@latest</code> to 1.52.2</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/taiki-e/install-action/compare/v2.90.3...v2.90.5\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-23T16:37:08Z",
          "tree_id": "f7c31c111faafc6b0413cd43409df4b9f3334336",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/e85a6b4a3b7c8c0128bb543c9a95f75205eea000"
        },
        "date": 1795460876162,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1684.39375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1624.8799804687499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1334.5322265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 7.6021484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 42.92294921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 7.37607421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.2232421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 1.966015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 10.9162109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 1.8486328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.03017578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 959.7318359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 235.4380859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 936.92451171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 233.635546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 566.24404296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 57.5953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 582.59775390625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 517.5947265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 59.11376953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1546.29833984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1182.12734375,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "alexpax@amazon.co.uk",
            "name": "Alessandro Passaro",
            "username": "passaro"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "7b46fd173351979f727692c721f61df1a747e4c0",
          "message": "Test the errno and error metadata of failed metadata requests (#2060)\n\nThis change follows up on #2048, which runs the S3-semantics tests\nagainst a local S3 mock server. A table-driven test in\n`tests/fs/error_mapping.rs` checks how the file system reports S3 error\nresponses to its metadata requests. Each case makes a request on the\nlocal mock server fail with an S3 error response. It then runs a file\nsystem operation that sends the request and checks the errno of the\noperation and the error metadata that the event log records. The table\npins down the errno and the logged error metadata of each failure. A\nchange to the client behind the metadata requests then can't change them\nunnoticed.\n\nThe 21 cases:\n\n* HeadObject: not found, access denied, throttling (`SlowDown`) and an\ninternal error (HTTP 500).\n* ListObjectsV2: for a lookup, no such bucket, access denied, throttling\nand an internal error. For a directory listing, access denied.\n* DeleteObject: no such bucket, access denied, throttling and an\ninternal error.\n* RenameObject: no such key, a failed condition, not implemented, a key\nthat is too long, an invalid request, access denied, throttling and an\ninternal error.\n\n### Does this change impact existing behavior?\n\nNo. The change only adds a test.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. The change only adds a test.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-11-26T15:05:56Z",
          "tree_id": "4d3736db3fe54d396beeb2e81959f9ab19602f0e",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/7b46fd173351979f727692c721f61df1a747e4c0"
        },
        "date": 1795714407314,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1686.5254882812499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1652.7916015624999,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1385.44638671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 9.07783203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 45.66318359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.9544921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 44.15029296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.12509765625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.21640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.20859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.2048828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1062.10361328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 248.147265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1061.10302734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 240.4228515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 668.91806640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 61.91484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 619.978515625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 588.17568359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 60.26513671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1561.05341796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1119.360546875,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "5381483+muddyfish@users.noreply.github.com",
            "name": "Simon Beal",
            "username": "muddyfish"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "57e62f51966eb06975e633ede5a0fd6a2e94ef1f",
          "message": "Build release packages with cargo-zigbuild on Amazon Linux 2023. (#2045)\n\nMigrate the production image build from Centos7 to AL2023.\nWe're changing to drop Centos as it's been end of life for a significant\nperiod, and AL2023 still receives updates.\n\nWe're using zigbuild rather than a sysroot as zigbuild 'just worked',\nand a sysroot had a dependency on downloading the glibc version from\nCentos vault.\n\n### Does this change impact existing behavior?\n\nNo known breaking changes. \n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo.\n\n---\n\n### Testing\n\nTried installing using AppStream using Rocky8 with FIPS mode:\n\n- `./mount-s3.rpm` is the latest official build\n- `./mount-s3-1.25.1+unofficial-x86_64.rpm` is the build created using\nGH actions on this PR.\n\n```\n[ImageBuilderAdmin@ip-198-19-112-68 ~]$ sudo yum install ./mount-s3.rpm\nLast metadata expiration check: 0:31:14 ago on Tue 24 Nov 2026 04:16:39 PM UTC.\nDependencies resolved.\n================================================================================\n Package          Architecture   Version             Repository            Size\n================================================================================\nInstalling:\n mount-s3         x86_64         1.25.0-1            @commandline          15 M\n\nTransaction Summary\n================================================================================\nInstall  1 Package\n\nTotal size: 15 M\nInstalled size: 70 M\nIs this ok [y/N]: y\nDownloading Packages:\nRunning transaction check\nTransaction check succeeded.\nRunning transaction test\nError: Transaction test error:\n  package mount-s3-1.25.0-1.x86_64 does not verify: no digest\n\n[ImageBuilderAdmin@ip-198-19-112-68 ~]$ sudo yum install ./mount-s3-1.25.1+unofficial-x86_64.rpm \nLast metadata expiration check: 0:31:21 ago on Tue 24 Nov 2026 04:16:39 PM UTC.\nDependencies resolved.\n================================================================================\n Package        Architecture Version                   Repository          Size\n================================================================================\nInstalling:\n mount-s3       x86_64       1.25.1+unofficial-1       @commandline        15 M\n\nTransaction Summary\n================================================================================\nInstall  1 Package\n\nTotal size: 15 M\nInstalled size: 65 M\nIs this ok [y/N]: y\nDownloading Packages:\nRunning transaction check\nTransaction check succeeded.\nRunning transaction test\nTransaction test succeeded.\nRunning transaction\n  Preparing        :                                                        1/1 \n  Installing       : mount-s3-1.25.1+unofficial-1.x86_64                       1/1 \n  Verifying        : mount-s3-1.25.1+unofficial-1.x86_64                                   1/1 \n\nInstalled:\n  mount-s3-1.25.1+unofficial-1.x86_64                                                                                 \n\nComplete!\n\n```\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Simon Beal <simobeal@amazon.com>",
          "timestamp": "2026-11-26T16:54:40Z",
          "tree_id": "7fc0b4d08802f5b606fbdbb83fa7e856467f5ca6",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/57e62f51966eb06975e633ede5a0fd6a2e94ef1f"
        },
        "date": 1795720860950,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1700.125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1657.25,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1392.523046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 9.27119140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 45.69287109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 9.03251953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 45.111328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.32060546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.42333984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.24228515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.0265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1062.3783203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 247.9904296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1044.4349609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 244.5927734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 679.17890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.999609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 631.219140625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 594.08994140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 60.94296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1623.93955078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1099.6828125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "alexpax@amazon.co.uk",
            "name": "Alessandro Passaro",
            "username": "passaro"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "49a26af2a299fcec2250e82d58b6f39d2854efff",
          "message": "Run the FUSE reftests on their own in-memory mount (#2062)\n\nThis change follows up on #2048, which runs the S3-semantics tests\nagainst a local S3 mock server. The FUSE reference tests, which #2048\nleft on `mock_session`, mount with `create_fuse_session` on a\n`MockClient` with the settings that `mock_session` used. Their\nsuperblock runs on an `InMemoryMetadata` over the client's bucket.\n\n* The tests add their seed files to the bucket directly.\n* `create_fuse_session` takes the superblock's metadata client. The\nother test sessions pass their data client.\n* `mock_session` had no other users and is removed, together with\n`MockTestClient`.\n\n### Does this change impact existing behavior?\n\nNo. The change only modifies tests.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. Only tests change.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-11-30T11:16:21Z",
          "tree_id": "a1e2013e74ce269046209e8b6e9e2c79052bf06c",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/49a26af2a299fcec2250e82d58b6f39d2854efff"
        },
        "date": 1796046115301,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1686.78681640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1633.34248046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1365.68720703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.88349609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 43.73427734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 9.2849609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.62890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.041015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.2853515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.288671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.1919921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1057.17763671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 245.2126953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1023.116796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 243.726953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 672.7501953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 58.3970703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 611.54482421875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 550.82841796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 59.4830078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1493.266796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1118.44052734375,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "7262f48bb0d4e221c85d02e393f57b5af50df465",
          "message": "Bump aws-actions/amazon-ecr-login from 2.1.7 to 2.2.0 (#2064)\n\nBumps\n[aws-actions/amazon-ecr-login](https://github.com/aws-actions/amazon-ecr-login)\nfrom 2.1.7 to 2.2.0.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/releases\">aws-actions/amazon-ecr-login's\nreleases</a>.</em></p>\n<blockquote>\n<h2>v2.2.0</h2>\n<p>See the <a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/blob/HEAD/CHANGELOG.md\">changelog</a>\nfor details about the changes included in this release.</p>\n</blockquote>\n</details>\n<details>\n<summary>Changelog</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/blob/main/CHANGELOG.md\">aws-actions/amazon-ecr-login's\nchangelog</a>.</em></p>\n<blockquote>\n<h1>Changelog</h1>\n<p>All notable changes to this project will be documented in this file.\nSee <a\nhref=\"https://github.com/conventional-changelog/standard-version\">standard-version</a>\nfor commit guidelines.</p>\n<h2><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/compare/v2.1.7...v2.2.0\">2.2.0</a>\n(2026-11-17)</h2>\n<h3>Features</h3>\n<ul>\n<li>add opt-in ECR global token support (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1424\">#1424</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/fe4daf009b3a8756356675025552d1922de0f046\">fe4daf0</a>)</li>\n</ul>\n<h3>Dependency Updates</h3>\n<ul>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1111.0 to 3.1116.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1253\">#1253</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/d77be086ce0f0b67e13bd993362f4129ac247feb\">d77be08</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1116.0 to 3.1121.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1273\">#1273</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/667cd9c4e7b65fd1b8418a61df3d9a22a71fc859\">667cd9c</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1121.0 to 3.1127.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1289\">#1289</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/b83c8245598562d141523c84f7368cea7984ee25\">b83c824</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1127.0 to 3.1131.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1305\">#1305</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/8a2bd4275a02ffeab057042a5c4d7c025b142c7b\">8a2bd42</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1131.0 to 3.1136.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1318\">#1318</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/34357e611212397a463ad581e57cefed6a4dc829\">34357e6</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1136.0 to 3.1141.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1333\">#1333</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/c97caf7b75298d22a260a2f1ecd009cd9c667a6a\">c97caf7</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1141.0 to 3.1146.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1346\">#1346</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/a0350f8254a7da575682aa6f3712e193b233f4b3\">a0350f8</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1146.0 to 3.1149.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1358\">#1358</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/5880ccb7cfda7ed3b4f0338a212dd46e01649ef6\">5880ccb</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1149.0 to 3.1152.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1373\">#1373</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/b241197de40b19bf65f9895bbb7d6ddd5b4fe3ab\">b241197</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1152.0 to 3.1156.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1383\">#1383</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/f42d060e5f42bb57f5d89a7e433efa15f9448cf8\">f42d060</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1156.0 to 3.1161.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1399\">#1399</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/bce8068c3a05c3a9b28f941c38cffa10eeae6b39\">bce8068</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1161.0 to 3.1164.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1415\">#1415</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/a53192e64bdc723f6a067602c8041983603a9370\">a53192e</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1111.0 to 3.1116.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1256\">#1256</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/268395a9fed6c3e49961e02701f51cb31cee7549\">268395a</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1116.0 to 3.1121.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1271\">#1271</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/a5cf8daf7365262f0005eedb9fa91248ca7979f8\">a5cf8da</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1121.0 to 3.1127.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1290\">#1290</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/bee649859ca817ebbf3e6e1d4d2744721530a002\">bee6498</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1127.0 to 3.1131.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1304\">#1304</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/633587091c3843d497237fc45c71b0ba2529d922\">6335870</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1131.0 to 3.1136.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1316\">#1316</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/c1301e0f0296fab318e337db5ca04e295a3254b0\">c1301e0</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1136.0 to 3.1141.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1334\">#1334</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/d4efd086724ede00051645ab0fd3ddd2e578ea9d\">d4efd08</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1141.0 to 3.1146.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1347\">#1347</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/c7c349a828d9e8ef1ee129acc35d776742a76747\">c7c349a</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1146.0 to 3.1149.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1360\">#1360</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/a28ab7c3b8118298043cc27ab287e396156a445a\">a28ab7c</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1149.0 to 3.1152.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1371\">#1371</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/3ce706348ae6eb9c20d74913994fac5487378a31\">3ce7063</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1152.0 to 3.1156.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1384\">#1384</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/1d86e0f81cf68d3cb1ba94cf2c85a89b5901e8d7\">1d86e0f</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1156.0 to 3.1161.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1398\">#1398</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/1bdae0846321b28fc6fbd80f038a89964d2a68e6\">1bdae08</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1161.0 to 3.1164.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1414\">#1414</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/80919dcc614f33e653c50e91936fc40d1fce8f54\">80919dc</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1254\">#1254</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/fe6925768c853f314f5b06a7b3e27cc718453190\">fe69257</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1270\">#1270</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/b0dfc4f85f336a27df3594c5776c924495f77cf2\">b0dfc4f</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1287\">#1287</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/56dd452aa0b8d3ac7f51ccb0ccfed3d34991c752\">56dd452</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1306\">#1306</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/f86ef81cfb103fbe2b51d4b7d9a32db70aa4b8a3\">f86ef81</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1317\">#1317</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/13caf73967624917ec1d94da65c0c831e9ecf1dd\">13caf73</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1332\">#1332</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/b1a9f931a8ac79dab8bd82fef22dd5c060cbd403\">b1a9f93</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1348\">#1348</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/2f8102fcdf4f26b6e586d0187ac83641adf589fd\">2f8102f</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1359\">#1359</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/d8d28ee32197d762ff82afedaedc156380d5dfed\">d8d28ee</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1372\">#1372</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/46fcfa2e15e4e99d5c3f8f2d91b34fb362d19507\">46fcfa2</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1385\">#1385</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/f167ea6cefe02210360aab159c3390cbf7b8de3e\">f167ea6</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1397\">#1397</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/f5239839dc15362bf2ff6816878ab608994634db\">f523983</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1413\">#1413</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/29529890d5f195274574aa198a815a9929623923\">2952989</a>)</li>\n</ul>\n<!-- raw HTML omitted -->\n</blockquote>\n<p>... (truncated)</p>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/7290e214a610b32bc0eef81748948b6d466a8783\"><code>7290e21</code></a>\nchore(release): 2.2.0</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/35dfb302061979936da5cef0093650c138c4d3c9\"><code>35dfb30</code></a>\nchore: Update dist (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1426\">#1426</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/fe4daf009b3a8756356675025552d1922de0f046\"><code>fe4daf0</code></a>\nfeat: add opt-in ECR global token support (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1424\">#1424</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/c51eb16b3f25404bab7131c5626ff7c406f4d996\"><code>c51eb16</code></a>\nchore: Update dist (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1422\">#1422</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/80919dcc614f33e653c50e91936fc40d1fce8f54\"><code>80919dc</code></a>\nchore(deps): bump <code>@​aws-sdk/client-ecr-public</code> from 3.1161.0\nto 3.1164.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1414\">#1414</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/d445b7fd8cde06e64bf8a33da72149a102b4063e\"><code>d445b7f</code></a>\nchore: Update dist (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1419\">#1419</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/29529890d5f195274574aa198a815a9929623923\"><code>2952989</code></a>\nchore(deps): bump <code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1413\">#1413</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/a53192e64bdc723f6a067602c8041983603a9370\"><code>a53192e</code></a>\nchore(deps): bump <code>@​aws-sdk/client-ecr</code> from 3.1161.0 to\n3.1164.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1415\">#1415</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/57759a3d9d9b97bc5174729ec357f6e75af047e1\"><code>57759a3</code></a>\nchore(deps-dev): bump globals from 17.13.0 to 17.14.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1412\">#1412</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/ee2ea2a59f8987a92a17393fa13446b5a68e5d59\"><code>ee2ea2a</code></a>\nchore: Update dist (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1410\">#1410</a>)</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/compare/03f1aad4c6c7ffd436567f42f9384779290529bd...7290e214a610b32bc0eef81748948b6d466a8783\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=aws-actions/amazon-ecr-login&package-manager=github_actions&previous-version=2.1.7&new-version=2.2.0)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T11:38:40Z",
          "tree_id": "8f8a267dfdca4ef833742f1694271d2ae2025f15",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/7262f48bb0d4e221c85d02e393f57b5af50df465"
        },
        "date": 1796049354656,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1679.21689453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1649.1788085937499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1409.27099609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 9.04375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 44.253515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 9.00537109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 43.68837890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.02841796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.101953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.1982421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.123828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1065.08544921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 246.14482421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1035.9783203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 244.9462890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 669.9970703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 61.54970703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 622.823046875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 571.41630859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 60.3263671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1438.1099609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1094.40517578125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "1d4cabf84a427cdf0a59a1ec3a257de540510172",
          "message": "Bump astral-sh/setup-uv from 10.3.3 to 10.4.0 (#2065)\n\nBumps [astral-sh/setup-uv](https://github.com/astral-sh/setup-uv) from\n10.3.3 to 10.4.0.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/astral-sh/setup-uv/releases\">astral-sh/setup-uv's\nreleases</a>.</em></p>\n<blockquote>\n<h2>v10.4.0 🌈 New input <code>require-checksums</code> and bug\nfixing</h2>\n<h2>Changes</h2>\n<p>This release adds the new input <code>require-checksums</code>. Its\n<code>false</code> by default and when you enable it, it will fail the\naction when no checksum is known for a release. This can happen when you\nuse <code>version: latest</code> and the version of\n<code>astral-sh/setup-uv</code> that you are running does not bundle the\nknown checksum for the uv version just released. In that case you can\nalways supply the checksum yourself using the <code>checksum</code>\ninput.</p>\n<p>It is also a second layer of defense when using <code>version:\nlatest-known</code></p>\n<hr />\n<p>Special thanks to <a\nhref=\"https://github.com/yamamoto7\"><code>@​yamamoto7</code></a> that\nfixed using PEP440 specifiers in the <code>version</code> and <a\nhref=\"https://github.com/zsol\"><code>@​zsol</code></a> for fixing\n<code>cache-python: true</code> on Windows runners.</p>\n<h2>🐛 Bug fixes</h2>\n<ul>\n<li>fix: resolve partial PEP 440 specifiers with PEP 440 semantics <a\nhref=\"https://github.com/yamamoto7\"><code>@​yamamoto7</code></a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1128\">#1128</a>)</li>\n<li>Repair cached Python directory junctions on Windows <a\nhref=\"https://github.com/zsol\"><code>@​zsol</code></a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1122\">#1122</a>)</li>\n</ul>\n<h2>🚀 Enhancements</h2>\n<ul>\n<li>Add the <code>require-checksums</code> input <a\nhref=\"https://github.com/woodruffw\"><code>@​woodruffw</code></a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1139\">#1139</a>)</li>\n</ul>\n<h2>🧰 Maintenance</h2>\n<ul>\n<li>chore: update known checksums for 0.13.9 @<a\nhref=\"https://github.com/apps/github-actions\">github-actions[bot]</a>\n(<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1147\">#1147</a>)</li>\n<li>Update CI Node.js to 24.22.1 for the eMudhra fix <a\nhref=\"https://github.com/woodruffw\"><code>@​woodruffw</code></a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1146\">#1146</a>)</li>\n<li>Pin astral-sh/github-actions to 2026.11.16.0 <a\nhref=\"https://github.com/woodruffw\"><code>@​woodruffw</code></a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1145\">#1145</a>)</li>\n<li>chore: update known checksums for 0.13.8 @<a\nhref=\"https://github.com/apps/github-actions\">github-actions[bot]</a>\n(<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1131\">#1131</a>)</li>\n<li>Fix workflow tests after ubuntu-latest switch to 26.04 <a\nhref=\"https://github.com/eifinger\"><code>@​eifinger</code></a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1129\">#1129</a>)</li>\n<li>Run demudhra first on macOS <a\nhref=\"https://github.com/woodruffw\"><code>@​woodruffw</code></a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1125\">#1125</a>)</li>\n<li>chore: update known checksums for 0.13.7 @<a\nhref=\"https://github.com/apps/github-actions\">github-actions[bot]</a>\n(<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1124\">#1124</a>)</li>\n</ul>\n<h2>📚 Documentation</h2>\n<ul>\n<li>docs: update version references to v10.3.3 @<a\nhref=\"https://github.com/apps/github-actions\">github-actions[bot]</a>\n(<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1120\">#1120</a>)</li>\n</ul>\n<h2>⬆️ Dependency updates</h2>\n<ul>\n<li>chore(deps): bump zizmorcore/zizmor-action from 0.6.4 to 0.7.1 @<a\nhref=\"https://github.com/apps/dependabot\">dependabot[bot]</a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1144\">#1144</a>)</li>\n<li>chore(deps): roll up Dependabot dependency updates <a\nhref=\"https://github.com/eifinger\"><code>@​eifinger</code></a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1130\">#1130</a>)</li>\n<li>chore(deps): bump release-drafter/release-drafter from 7.7.0 to\n7.9.0 @<a href=\"https://github.com/apps/dependabot\">dependabot[bot]</a>\n(<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1121\">#1121</a>)</li>\n</ul>\n</blockquote>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/1db35dd8eee11c5894872e0b383ae6c406cf738d\"><code>1db35dd</code></a>\nchore: update known checksums for 0.13.9 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1147\">#1147</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/b0fdc328c65964c12e997446c1c75b18577b9f1a\"><code>b0fdc32</code></a>\nUpdate CI Node.js to 24.22.1 for the eMudhra fix (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1146\">#1146</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/de938e707d6c238b34e29b5770a011e3155e2a3c\"><code>de938e7</code></a>\nAdd the <code>require-checksums</code> input (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1139\">#1139</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/fc0acc2d6f3ebbe375e86ac365172fe5bcf926a4\"><code>fc0acc2</code></a>\nPin astral-sh/github-actions to 2026.11.16.0 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1145\">#1145</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/17e0973e660f96e80ee1c1b479ad9464a56d346c\"><code>17e0973</code></a>\nchore(deps): bump zizmorcore/zizmor-action from 0.6.4 to 0.7.1 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1144\">#1144</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/963ce8fe9e4fb39553bd07a010f5e986c4dcff9d\"><code>963ce8f</code></a>\nchore: update known checksums for 0.13.8 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1131\">#1131</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/5e83ccf689000bf635d77af2cdbad36ca1397375\"><code>5e83ccf</code></a>\nchore(deps): roll up Dependabot dependency updates (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1130\">#1130</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/898180d41d2947dacf2409060a43f19895a4c95a\"><code>898180d</code></a>\nfix: resolve partial PEP 440 specifiers with PEP 440 semantics (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1128\">#1128</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/bd4d5efd86ffcc60e217645fd6b405a4d0d1ee13\"><code>bd4d5ef</code></a>\nFix workflow tests after ubuntu-latest switch to 26.04 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1129\">#1129</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/0a73d6eb01c0201c8fc84847d0f4425b704ad66d\"><code>0a73d6e</code></a>\nchore(deps): bump release-drafter/release-drafter from 7.7.0 to 7.9.0\n(<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1121\">#1121</a>)</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/astral-sh/setup-uv/compare/68559e99cc807c1eb7e9238fd43a15bba460eec2...1db35dd8eee11c5894872e0b383ae6c406cf738d\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=astral-sh/setup-uv&package-manager=github_actions&previous-version=10.3.3&new-version=10.4.0)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T11:41:09Z",
          "tree_id": "f1d14bb9eb963efe46f728ce002252d502991cd9",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/1d4cabf84a427cdf0a59a1ec3a257de540510172"
        },
        "date": 1796052719965,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1666.55615234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1634.8255859375001,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1388.58271484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.96123046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 44.96201171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.96767578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 43.74443359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.030859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.30107421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.19931640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.92900390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1049.10166015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 243.7255859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1035.56298828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 241.97783203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 659.90908203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 59.474609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 595.734765625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 577.240234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 59.86005859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1621.7013671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 936.47041015625,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "6fd1de32926b3e4b9070af6c858f2a2ec31a793a",
          "message": "Bump taiki-e/install-action from 2.90.5 to 2.90.8 (#2067)\n\nBumps\n[taiki-e/install-action](https://github.com/taiki-e/install-action) from\n2.90.5 to 2.90.8.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/taiki-e/install-action/releases\">taiki-e/install-action's\nreleases</a>.</em></p>\n<blockquote>\n<h2>2.90.8</h2>\n<ul>\n<li>\n<p>Update <code>wasmtime@latest</code> to 51.0.0.</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.11.11.</p>\n</li>\n<li>\n<p>Update <code>cargo-llvm-cov@latest</code> to 0.9.2.</p>\n</li>\n</ul>\n<h2>2.90.7</h2>\n<ul>\n<li>\n<p>Update <code>wasmtime@latest</code> to 50.0.3.</p>\n</li>\n<li>\n<p>Update <code>vacuum@latest</code> to 0.42.1.</p>\n</li>\n<li>\n<p>Update <code>trunk@latest</code> to 0.22.2.</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.11.10.</p>\n</li>\n<li>\n<p>Update <code>kache@latest</code> to 2.2.0.</p>\n</li>\n<li>\n<p>Update <code>jaq@latest</code> to 3.2.0.</p>\n</li>\n<li>\n<p>Update <code>cargo-sort@latest</code> to 2.1.5.</p>\n</li>\n<li>\n<p>Update <code>cargo-deny@latest</code> to 0.22.0.</p>\n</li>\n</ul>\n<h2>2.90.6</h2>\n<ul>\n<li>\n<p>Update <code>wasmtime@latest</code> to 50.0.2.</p>\n</li>\n<li>\n<p>Update <code>vacuum@latest</code> to 0.41.0.</p>\n</li>\n<li>\n<p>Update <code>uv@latest</code> to 0.13.9.</p>\n</li>\n<li>\n<p>Update <code>tombi@latest</code> to 1.11.3.</p>\n</li>\n<li>\n<p>Update <code>syft@latest</code> to 1.57.2.</p>\n</li>\n<li>\n<p>Update <code>prek@latest</code> to 0.5.11.</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.11.9.</p>\n</li>\n<li>\n<p>Update <code>kingfisher@latest</code> to 2.19.1.</p>\n</li>\n<li>\n<p>Update <code>dprint@latest</code> to 0.65.0.</p>\n</li>\n<li>\n<p>Update <code>cargo-machete@latest</code> to 0.10.1.</p>\n</li>\n<li>\n<p>Update <code>cargo-deny@latest</code> to 0.21.0.</p>\n</li>\n<li>\n<p>Update <code>biome@latest</code> to 2.6.8.</p>\n</li>\n</ul>\n</blockquote>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/fe3acb53a98b62c772db35de75ce0e4595e7ca8c\"><code>fe3acb5</code></a>\nRelease 2.90.8</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/065f8025f86509622fb619d973b977eced210aa4\"><code>065f802</code></a>\nUpdate <code>wasmtime@latest</code> to 51.0.0</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/cd28a3f76c317d51c0d1c77ee8697dcdd70f4b8e\"><code>cd28a3f</code></a>\nUpdate <code>mise@latest</code> to 2026.11.11</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/8a0aeaf3cada119371d3d628125bad81bc05c3d0\"><code>8a0aeaf</code></a>\nUpdate kache manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/a54ba3eae7b7d1533276c2ba6420ed003e5738db\"><code>a54ba3e</code></a>\nUpdate <code>cargo-llvm-cov@latest</code> to 0.9.2</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/25f51f6b1bf4e18876107cece836f4f77ac17c8c\"><code>25f51f6</code></a>\nRelease 2.90.7</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/b88b3072ed557655e3044bb4ff4ec592c47ee685\"><code>b88b307</code></a>\ncodegen: Mark coreutils 0.13.0 as broken</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/e8faa158484ebb667e0fee35517f0d506f454424\"><code>e8faa15</code></a>\nUpdate wasmtime manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/b9d33eece9998acb44e8a002dd6d8eed0b5cd6a7\"><code>b9d33ee</code></a>\nUpdate changelog</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/6f3ef0cfb051a582fa6848dd6ebecd806a4c782b\"><code>6f3ef0c</code></a>\nUpdate .deny.toml</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/taiki-e/install-action/compare/v2.90.5...v2.90.8\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=taiki-e/install-action&package-manager=github_actions&previous-version=2.90.5&new-version=2.90.8)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T11:45:16Z",
          "tree_id": "1f3debea9d14309e163a719cb42def11d6080362",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/6fd1de32926b3e4b9070af6c858f2a2ec31a793a"
        },
        "date": 1796053246536,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1683.78984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1620.88642578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1388.9708984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.9958984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 43.8595703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 9.178515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.80859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.07919921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.03671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.24248046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.12783203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1047.9931640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 245.076171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1057.5521484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 242.1013671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 679.61123046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 56.9244140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 624.51962890625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 536.337109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 59.5728515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1393.02451171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 968.4001953125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "b98d3cc11203835d764dbe9aa17d9145d8aa847c",
          "message": "Bump EmbarkStudios/cargo-deny-action from 2.1.1 to 2.1.3 (#2066)\n\nBumps\n[EmbarkStudios/cargo-deny-action](https://github.com/embarkstudios/cargo-deny-action)\nfrom 2.1.1 to 2.1.3.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/embarkstudios/cargo-deny-action/releases\">EmbarkStudios/cargo-deny-action's\nreleases</a>.</em></p>\n<blockquote>\n<h2>Release 2.1.3 - cargo-deny 0.22.0</h2>\n<h3>Changed</h3>\n<ul>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/923\">PR#923</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/920\">#920</a>\nby emitting a new <code>advisory-withdrawn</code> diagnostic when an\nignored advisory has been withdrawn in the advisory database and the\nignore can be removed, instead of emitting\n<code>advisory-not-detected</code>.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/924\">PR#924</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/922\">#922</a>\nby changing <code>advisories.unmaintained</code> to default to\n<code>workspace</code> scope instead of <code>all</code>.</li>\n</ul>\n<h2>Release 2.1.2 - cargo-deny 0.21.0</h2>\n<h3>Fixed</h3>\n<ul>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/893\">PR#893</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/892\">#892</a>\nby correctly handling url matching when using IP hosts.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/895\">PR#895</a>\nfixed an issue where <code>--target</code> could not be passed multiple\ntimes in the CLI.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/885\">PR#885</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/772\">#772</a>\nby not emitting diagnostics for unused workspace dependencies when those\ncrates were explicitly excluded from the graph by the user.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/887\">PR#887</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/707\">#707</a>\nby ignoring renamed packages when checking for workspace\nduplicates.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/902\">PR#902</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/898\">#898</a>\nby adding the <a\nhref=\"https://embarkstudios.github.io/cargo-deny/checks/bans/diags.html#unmatched-allow-build-script\"><code>unmatched-allow-build-script</code></a>\nand <a\nhref=\"https://embarkstudios.github.io/cargo-deny/checks/bans/diags.html#allowed-crate-without-build-script\"><code>allowed-crate-without-build-script</code></a>\ndiagnostics.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/911\">PR#911</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/910\">#910</a>\nby visiting each crate once when checking build-time dependents, so a\ndependency cycle no longer overflows the stack.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/915\">PR#915</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/914\">#914</a>\nby ignoring a trailing slash when exactly matching source urls, so that\n<a\nhref=\"https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html#ignore-sources\"><code>licenses.private.ignore-sources</code></a>\ncan match sparse registries.</li>\n</ul>\n<h3>Added</h3>\n<ul>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/899\">PR#899</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/896\">#896</a>\nby searching for configuration in <code>.config</code> as well.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/904\">PR#904</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/754\">#754</a>\nand <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/889\">#889</a>\nby adding 3 new configuration fields:\n<ul>\n<li><a\nhref=\"https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html#ignore-expiry\"><code>advisories.ignore-expiry</code></a>\n- The default duration after the publishing of an advisory that an\n<code>advisories.ignore</code> will function for it. Once the current\ndate surpasses that expiry the ignore will not prevent the diagnostic\nfor the advisory being emitted. This also accepts an absolute date.</li>\n<li><a\nhref=\"https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html#expiry\"><code>advisories.ignore.expiry</code></a>\nis the same as the above, but scoped to a particular ignore. This value\noverrides the default.</li>\n<li><a\nhref=\"https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html#allow\"><code>advisories.ignore.allow</code></a>\nonly allows specific crates by <a\nhref=\"https://embarkstudios.github.io/cargo-deny/checks/cfg.html#package-specs\">PackageSpec</a>\nto depend on the crate(s) that the advisory applies to, intended to\nprevent new crates or versions from being added to the graph that\nincrease the number of edges and thus making it harder to update/remove\nthe affected crate.</li>\n</ul>\n</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/906\">PR#906</a>\nchanged the diagnostics for advisories and yanked crates to\nconditionally show the <code>(try cargo update -p &lt;affected\ncrate&gt;)</code> and instead detect if any dependents use 1 or more\nversion requirements that preclude updating to an\nunaffected/patched/unyanked version.</li>\n</ul>\n<h3>Deprecated</h3>\n<ul>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/903\">PR#903</a>\ndeprecated the <code>advisories.git-fetch-with-cli</code> configuration\nfield, which has done nothing since <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/830\">PR#830</a>.</li>\n</ul>\n</blockquote>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/EmbarkStudios/cargo-deny-action/commit/17aeb3c839e42274e2b8adf721c8c65edfdc74dd\"><code>17aeb3c</code></a>\nBump to 0.22.0</li>\n<li><a\nhref=\"https://github.com/EmbarkStudios/cargo-deny-action/commit/70f81531115945ba6eb6b941ec9d39d063438eb9\"><code>70f8153</code></a>\nBump to 0.21.0</li>\n<li><a\nhref=\"https://github.com/EmbarkStudios/cargo-deny-action/commit/9c67a826e39827395bfa619cd85cb2aaeb43cfaa\"><code>9c67a82</code></a>\nFix template</li>\n<li><a\nhref=\"https://github.com/EmbarkStudios/cargo-deny-action/commit/6c2969969cbf56ffc51b64df89b258a816bc335d\"><code>6c29699</code></a>\nUpdate README.md (<a\nhref=\"https://redirect.github.com/embarkstudios/cargo-deny-action/issues/108\">#108</a>)</li>\n<li>See full diff in <a\nhref=\"https://github.com/embarkstudios/cargo-deny-action/compare/3c6349835b2b7b196a839186cb8b78e02f7b5f25...17aeb3c839e42274e2b8adf721c8c65edfdc74dd\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=EmbarkStudios/cargo-deny-action&package-manager=github_actions&previous-version=2.1.1&new-version=2.1.3)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T13:18:34Z",
          "tree_id": "790b8c9299a79e5ff08b24457aa95417151f42f2",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/b98d3cc11203835d764dbe9aa17d9145d8aa847c"
        },
        "date": 1796056803254,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1675.47900390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1625.43125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1378.005859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.9451171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 43.70244140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.95078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.75771484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.03994140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 10.87490234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.22236328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.07216796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1045.88427734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 243.0599609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1036.0806640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 243.04033203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 640.012109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 59.39404296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 609.011328125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 536.042578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 57.82783203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1513.60078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 948.3427734375,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "8de3996a7dc8b86ce588fc0877f72da1fc3c4754",
          "message": "Bump slackapi/slack-github-action from 4.0.0 to 4.1.0 (#2068)\n\nBumps\n[slackapi/slack-github-action](https://github.com/slackapi/slack-github-action)\nfrom 4.0.0 to 4.1.0.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/slackapi/slack-github-action/releases\">slackapi/slack-github-action's\nreleases</a>.</em></p>\n<blockquote>\n<h2>Slack GitHub Action v4.1.0</h2>\n<h3>Minor Changes</h3>\n<ul>\n<li>c28a16b: feat: log a warning with the reason a request failed when\nthe &quot;errors&quot; option is not true</li>\n</ul>\n<h3>Patch Changes</h3>\n<ul>\n<li>7eee320: fix: send requests through the configured proxy using the\nundici version that matches the node runtime</li>\n</ul>\n</blockquote>\n</details>\n<details>\n<summary>Changelog</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/slackapi/slack-github-action/blob/main/CHANGELOG.md\">slackapi/slack-github-action's\nchangelog</a>.</em></p>\n<blockquote>\n<h1>slack-github-action</h1>\n<h2>4.1.0</h2>\n<h3>Minor Changes</h3>\n<ul>\n<li>c28a16b: feat: log a warning with the reason a request failed when\nthe &quot;errors&quot; option is not true</li>\n</ul>\n<h3>Patch Changes</h3>\n<ul>\n<li>7eee320: fix: send requests through the configured proxy using the\nundici version that matches the node runtime</li>\n</ul>\n<h2>4.0.0</h2>\n<h3>Major Changes</h3>\n<ul>\n<li>\n<p>b1974f0: build: parse yaml with more strict multiline indentation\nrules</p>\n<p>Internal dependencies of <a\nhref=\"https://github.com/nodeca/js-yaml/blob/master/CHANGELOG.md#500---2026-06-20\"><code>js-yaml@v5</code></a>\nmake YAML parsing more strict and compliant with the YAML specification.\nIndentation is now required for values that span multiple lines against\nthe base value.</p>\n<p>See the YAML <a\nhref=\"https://yaml.org/spec/1.2.2/#63-line-prefixes\">line prefixes</a>\nspec for the expected indentation rule:</p>\n<pre lang=\"diff\"><code>  channel: &quot;C0123&quot;\n  text: &quot;first line\n<ul>\n<li>second line&quot;</li>\n</ul>\n<ul>\n<li>second line&quot;<br />\n</code></pre></li>\n</ul>\n</li>\n</ul>\n<h3>Patch Changes</h3>\n<ul>\n<li>654bb72: chore: provide global fetch proxied configurations with\nupdates to web api and webhook packages</li>\n</ul>\n<h2>3.0.5</h2>\n<h3>Patch Changes</h3>\n<ul>\n<li>96fddbe: fix: revert multiline yaml parsing indentation change</li>\n</ul>\n<h2>3.0.4</h2>\n<h3>Patch Changes</h3>\n<ul>\n<li>fa03fe4: refactor: send webhooks with the <a\nhref=\"https://docs.slack.dev/tools/node-slack-sdk/webhook\"><code>@slack/webhook</code></a>\npackage</li>\n</ul>\n<h2>3.0.3</h2>\n<h3>Patch Changes</h3>\n<!-- raw HTML omitted -->\n</blockquote>\n<p>... (truncated)</p>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/0bc3581177d9a0f8d555e07689384b376528e8fa\"><code>0bc3581</code></a>\nchore: release</li>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/787fe354cddf61df0a33bc349adf9fb80237e3fb\"><code>787fe35</code></a>\nchore: release (<a\nhref=\"https://redirect.github.com/slackapi/slack-github-action/issues/674\">#674</a>)</li>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/15ec5f2275116d6309f0758f65d9effc9a0ddbe2\"><code>15ec5f2</code></a>\nbuild(deps): bump <code>@​slack/webhook</code> from 8.0.2 to 8.1.0 (<a\nhref=\"https://redirect.github.com/slackapi/slack-github-action/issues/717\">#717</a>)</li>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/89b97563a4f31f4875dd87711581919e6bdc7107\"><code>89b9756</code></a>\nbuild(deps): bump <code>@​slack/web-api</code> from 8.4.0 to 8.5.0 (<a\nhref=\"https://redirect.github.com/slackapi/slack-github-action/issues/716\">#716</a>)</li>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/cd7f31ec0f098b406fd8f6a8808e3d11dee36185\"><code>cd7f31e</code></a>\nci: check Dependabot updates daily with a 7 day cooldown (<a\nhref=\"https://redirect.github.com/slackapi/slack-github-action/issues/713\">#713</a>)</li>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/7eee3205c7faf4eed27fa215b50d1fe5a1dc8e4f\"><code>7eee320</code></a>\nfix: proxy input always fails due to an undici version mismatch (<a\nhref=\"https://redirect.github.com/slackapi/slack-github-action/issues/675\">#675</a>)</li>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/d343670ff9ceb62df89a301c255f0910f8dca647\"><code>d343670</code></a>\nbuild(deps-dev): bump <code>@​biomejs/biome</code> from 2.6.4 to 2.6.8\n(<a\nhref=\"https://redirect.github.com/slackapi/slack-github-action/issues/712\">#712</a>)</li>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/54280802c42dff74cc29744adaf17f90cc269cbb\"><code>5428080</code></a>\nbuild(deps): bump <code>@​slack/web-api</code> from 8.2.0 to 8.4.0 (<a\nhref=\"https://redirect.github.com/slackapi/slack-github-action/issues/710\">#710</a>)</li>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/a7401f26c0f7ffe6985eaa71d90ada0306609d19\"><code>a7401f2</code></a>\nbuild(deps): bump undici from 8.12.3 to 8.12.4 (<a\nhref=\"https://redirect.github.com/slackapi/slack-github-action/issues/711\">#711</a>)</li>\n<li><a\nhref=\"https://github.com/slackapi/slack-github-action/commit/ec0f442b3b61fe8ac877eb1a78a9871b598e84e1\"><code>ec0f442</code></a>\nci: separate release notification errors for safe retries (<a\nhref=\"https://redirect.github.com/slackapi/slack-github-action/issues/708\">#708</a>)</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/slackapi/slack-github-action/compare/dcb1066f776dd043e64d0e8ba94ca15cc7e1875d...0bc3581177d9a0f8d555e07689384b376528e8fa\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=slackapi/slack-github-action&package-manager=github_actions&previous-version=4.0.0&new-version=4.1.0)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T13:35:09Z",
          "tree_id": "195b65438b977e87d8136d1b59e168f79daf1b4b",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/8de3996a7dc8b86ce588fc0877f72da1fc3c4754"
        },
        "date": 1796060565918,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1681.18115234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1639.32353515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1380.9283203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.5259765625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 42.33984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.96796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.78779296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.05126953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.06728515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.2130859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.0232421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1050.65576171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 238.04130859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1018.4787109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 241.60048828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 657.112109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.26376953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 583.0435546875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 543.53505859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 56.20625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1525.51748046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 986.2423828125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "alexpax@amazon.co.uk",
            "name": "Alessandro Passaro",
            "username": "passaro"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "64a54c55b9db9fcd5b69910920e07e30cacaab87",
          "message": "Build the unit tests' superblocks on in-memory metadata (#2061)\n\nThis change follows up on #2048, which runs the S3-semantics tests\nagainst a local S3 mock server. The unit tests of `mountpoint-s3-fs`\nbuild their superblocks on an `InMemoryMetadata`, in place of the\n`MetadataClient` implementation of `MockClient`.\n\n* The superblock tests (`superblock.rs`, `superblock/inode.rs` and\n`superblock/readdir.rs`) build a `MockBucket` for their\n`InMemoryMetadata`. They send no data requests and have no `MockClient`.\n* The file system tests in `fs.rs` keep their `MockClient`, which serves\nthe data requests. Their `InMemoryMetadata` reads the client's bucket.\n\n### Does this change impact existing behavior?\n\nNo. The change only modifies tests.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. Only tests change.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-11-30T16:18:26Z",
          "tree_id": "e7c4faaa5841c210cbd9a58e93d213c9ca90f2e0",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/64a54c55b9db9fcd5b69910920e07e30cacaab87"
        },
        "date": 1796066725274,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1676.0899414062499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1635.7723632812501,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1352.5849609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.600390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 44.274609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.41240234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 43.30927734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.0728515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 10.8138671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.0775390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.80283203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1012.506640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 231.41962890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1000.44599609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 232.99873046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 631.34228515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.5623046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 594.0466796875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 549.9140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 60.0794921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1509.9302734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 961.68408203125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "alexpax@amazon.co.uk",
            "name": "Alessandro Passaro",
            "username": "passaro"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "675572ecb0344579697ae209696078e66f239a63",
          "message": "Percent-encode the source key of RenameObject and CopyObject requests (#2077)\n\nS3 Express One Zone percent-decodes the `x-amz-rename-source` header of\na RenameObject request and takes the result as the source key.\n`S3CrtClient::rename_object` sent the key unencoded. A `%` followed by\ntwo hexadecimal digits in the key made S3 rename the object with the\ndecoded key instead, if there was one: renaming `a%41b.txt` renamed\n`aAb.txt`. Spaces at the start or end of the key were lost, because HTTP\ndrops them from header values: renaming `a.txt ` renamed `a.txt`.\nWithout such an object, the rename failed with \"No such file or\ndirectory\". Renaming a file with a non-ASCII name failed with an\ninput/output error, because S3 rejects non-ASCII bytes in the header. A\nnewline in the key made the CRT client refuse to send the request,\nbecause a newline isn't valid in a header value.\n\nThe client percent-encodes the source key, except for the unreserved\ncharacters of RFC 3986 and `/`, as it encodes keys in request paths. The\nheader holds the key alone. S3 reads a leading `/` or a bucket name in\nthe header as part of the key, unlike the examples in the RenameObject\nAPI reference (`/srcfilename.txt`) and in the user guide (`bucket/key`).\n\n`S3CrtClient::copy_object` also sent its source key unencoded, in the\n`x-amz-copy-source` header and in the source URI that the CRT client\nlooks up before the copy. Copies of keys with a `%` followed by two\nhexadecimal digits or non-ASCII characters failed with HTTP 403. Keys\nwith a space, a tab, a newline or characters such as `+`, `#` and `?`\nfailed with an invalid path error. The client percent-encodes the copy\nsource key in both places, with the same set of characters. Mountpoint\nitself doesn't copy objects.\n\n* A new S3 Express test renames objects whose keys have a percent\nescape, non-ASCII characters, a tab, a newline, a trailing space or\nother characters that the client encodes (space, `+`, `&`, `=`, `?` and\n`#`).\n* A new test copies objects with the same keys, on general purpose and\ndirectory buckets.\n\n### Does this change impact existing behavior?\n\nYes. Renames of such keys work on directory buckets. Copies of such keys\nwork on every bucket type. Callers of `S3CrtClient::rename_object` and\n`S3CrtClient::copy_object` must pass the plain source key: a source key\nthat they percent-encoded themselves is now encoded twice. Other renames\nand copies are unchanged.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nEntries in the `mountpoint-s3-client` and `mountpoint-s3` changelogs.\nFor `mountpoint-s3-client`, it is a breaking change: callers must now\npass the plain source key. No version change: both crates are already\nahead of their last releases (`mountpoint-s3-client` 0.24.0, a minor\nversion for the breaking change, and `mountpoint-s3` 1.25.1).\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-12-07T13:25:12Z",
          "tree_id": "2e003c9628737543a1ab5a717774276da393bc8e",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/675572ecb0344579697ae209696078e66f239a63"
        },
        "date": 1796658610717,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1694.1536132812498,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1651.78876953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1365.11552734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 7.57001953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 43.51875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 7.61298828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 43.04765625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.015234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.24375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.13251953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.978125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1028.4419921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 241.82939453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1022.1958984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 241.3966796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 543.49091796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 58.9892578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 595.84658203125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 550.406640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 58.2541015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1548.7994140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1111.9337890625,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "20302932+yerzhan7@users.noreply.github.com",
            "name": "Yerzhan Mazhkenov",
            "username": "yerzhan7"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "377034dc33679281bad850376eef84696d9c9056",
          "message": "Don't enable all features in the Amazon Linux vendor manifest (#2079)\n\nThe Amazon Linux spec generates `cargo-vendor.txt` with\n`%cargo_vendor_manifest`, which runs `cargo tree` with `--all-features`.\nThere's no need to include all features in the vendor manifest:\n`mount-s3` is built with the default features (`cargo build --release\n--bin mount-s3`).\n\nThis change runs the same command as `%cargo_vendor_manifest`, without\n`--all-features`:\n\n```diff\n--- %cargo_vendor_manifest (rust-toolset)\n+++ amzn.spec.template\n (\n set -euo pipefail\n %{__cargo} tree \\\n     --workspace \\\n     --offline \\\n     --edges normal,build \\\n     --no-dedupe \\\n-    --all-features \\\n     --prefix none \\\n     --format \"{p}\" \\\n     | grep -v \"$(pwd)\" \\\n     | sed -e \"s: (proc-macro)::\" \\\n     | sort -u \\\n     > cargo-vendor.txt\n )\n```\n\n### Does this change impact existing behavior?\n\nNo. The `mount-s3` binary is unchanged. `cargo-vendor.txt` no longer\nlists crates that are only used by non-default features.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo, this is a packaging-only change.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Yerzhan Mazhkenov <20302932+yerzhan7@users.noreply.github.com>",
          "timestamp": "2026-12-07T13:40:40Z",
          "tree_id": "46aa35cfe6d17878da3090f6a51a099e5d1de4d1",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/377034dc33679281bad850376eef84696d9c9056"
        },
        "date": 1796660673599,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1693.170703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1638.3640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1390.1346679687501,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.466015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 44.10185546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.24208984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 43.369140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.12333984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.27060546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.02900390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.858203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1013.42529296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 239.38447265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 994.48310546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 238.9240234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 645.23369140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 59.8765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 563.98505859375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 579.63701171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 60.27265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1606.59501953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 985.61103515625,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "20302932+yerzhan7@users.noreply.github.com",
            "name": "Yerzhan Mazhkenov",
            "username": "yerzhan7"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "51be59cbb8b550efb412ab0da56dc23e1a7269e6",
          "message": "Update CRT submodules to latest releases (#2087)\n\nUpdate the CRT submodules to the latest releases:\n\n* `aws-c-common` `v1.0.5` -> `v1.0.7`\n* `aws-c-http` `v1.3.0` -> `v1.3.1`\n* `aws-c-io` `v1.1.2` -> `v1.1.4`\n* `aws-c-s3` `v1.5.2` -> `v1.5.3`\n* `s2n-tls` `v1.7.14` -> `v1.7.15`\n\nAll other submodules are already at their latest release.\n\n### Does this change impact existing behavior?\n\nNo breaking changes. Changes in behavior:\n- Multipart uploads to SSE-KMS, DSSE-KMS or SSE-C encrypted objects,\nincluding through the bucket's default encryption, no longer give up on\na part after the UploadPart first-byte timeout and upload it again,\nwhich could make the upload fail with `InvalidPart`\n(awslabs/aws-c-s3#738, the cause identified in #1699). A stalled part in\nthese uploads now waits for the CRT's throughput monitor instead of\nbeing re-sent early.\n- HTTP/1.1 responses with neither `Content-Length` nor\n`Transfer-Encoding` are now read until the server closes the connection,\ninstead of completing with an empty body (awslabs/aws-c-http#550). S3,\nIMDS and the credential endpoints always send one of these headers.\n\nThe new `aws-c-s3` also strips `If-Match` from multipart upload\nrequests. Among uploads, `mountpoint-s3-client` only sets `If-Match` on\nsingle PutObject requests, which use the `DEFAULT` meta request type, so\nthis change does not affect it (unless a caller passes `If-Match` in\n`PutObjectParams::custom_headers`, which S3 rejected with 501 on\nmultipart uploads anyway).\n\nThe compressed `mountpoint-s3-crt-sys` crate is 9.57MiB, within the\n10MiB crates.io limit.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. The unreleased sections of `mountpoint-s3-crt-sys` (v0.18.1),\n`mountpoint-s3-crt` (v0.18.0) and `mountpoint-s3-client` (v0.24.0)\nalready include \"Update to latest CRT dependencies.\" and the version\nbumps since the v1.25.0 release.\n\n<details>\n  <summary>Full CRT changelog:</summary>\n\n```\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-common 45e930738..cbff09898:\n  > chore(release): patch-update to VERSION - 1.0.7\n  > allow other writers when aws_fopen opens a file read-only on Windows (#1322)\n  > Reject UTF-8 codepoints above U+10FFFF  (#1320)\n  > Add a check for missing NUMA function (#1321)\n  > chore(release): patch-update to VERSION - 1.0.6\n  > Windows build failure (#1311)\n  > Helper script update (#1310)\n  > Fix LTO build failure caused by signature mismatch in AVX2 base64 encoder (#1309)\n  > updating macos runner (#1308)\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-http f97e6cfeb..677d827be:\n  > chore(release): patch-update to VERSION - 1.3.1\n  > Fix unkown length response (#550)\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-io eac372568..250131216:\n  > chore(release): patch-update to VERSION - 1.1.4\n  > nw_socket: cancel a failed connection that is closing, and stop rescheduling failed receives (#865)\n  > chore(release): patch-update to VERSION - 1.1.3\n  > Fix crash in nw_socket (#864)\n  > fixing the misleading error (#863)\n  > Map `errSSLClosedNoNotify` on SSLWrite to `AWS_IO_SOCKET_CLOSED` (#862)\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-s3 bc923d67e..801646a5e:\n  > chore(release): patch-update to VERSION - 1.5.3\n  > Skip UploadPart first-byte timeout when part ETags aren't content MD5s (#738)\n  > use github workflow to update the rule set (#727)\n  > Fix: body read loop doesn't stop after cancel or failure (#732)\n  > Update S3 Ruleset & Partition and fix flacky tests.  (#725)\n  > updating macos runner (#714)\n  > fix: write CompleteMultipartUpload payload without whitespace (#704)\n  > [request messages]: also strip if-match from multipart messages (#713)\nSubmodule mountpoint-s3-crt-sys/crt/s2n-tls 036986196..814e7df1e:\n  > fix: enable ML-DSA with AWS-LC-FIPS 4 and stop offering it when unsupported (#6206)\n  > feat(bindings): export the s2n-tls crate version as PKG_VERSION (#6218)\n  > fix: add overflow guards when writing or reading hex (#6209)\n  > chore: metrics version bump v0.0.8 (#6210)\n  > fix(s2n-tls-tokio): clear IO context on drop (#6188)\n  > feat: add CloudFront upstream PQ-KX security policies (#6150)\n  > fix: validate session ticket freshness (#6205)\n  > fix(metrics): allow for incorrect monotonic clocks (#6211)\n  > fix: free DH params bignums on failure (#6195)\n  > test: allow larger HTTP/2 response headers in https_client test (#6212)\n  > fix: always initialize the block status variable (#6208)\n  > fix: erase client hello random after it is read in SSLv2 (#6203)\n  > fix: free EC key on failed point parse (#6197)\n  > fix: make s2n_calculate_stacktrace a no-op without stacktrace support (#6202)\n  > feat(metrics): add incompatible counters for compatibility profiles (#6183)\n  > fix: add NULL check for OpenSSL sk_X509_value call (#6204)\n  > fix: nullifies all pointers into client hello's raw msg after free (#6200)\n  > fix: prevent psk appends if a psk has been chosen (#6190)\n  > fix: initialize context in s2n_connection_set_write_fd (#6191)\n  > feat(metrics): report ML-DSA cert keys and signatures (#6194)\n  > feat: add s2n_connection_get_max_fragment_length (#6193)\n  > docs: clarify aws-kms-tls-auth trusts key material, not key ARNs (#6196)\n  > build(deps): bump cross-platform-actions/action from 1.7.0 to 1.8.0 in /.github/workflows in the all-gha-updates group (#6186)\n  > ci: auto-run security reviews for allowlisted bots (#6185)\n  > refactor: struct based encode/decode for session tickets (#6152)\n  > test: more cross-version tests to rust (#6176)\n  > docs: call out system trust store behavior (#6138)\n```\n\n</details>\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Yerzhan Mazhkenov <20302932+yerzhan7@users.noreply.github.com>",
          "timestamp": "2026-12-07T15:40:24Z",
          "tree_id": "23e014e50db7a4faa7ea928c5bfac6dc203888a8",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/51be59cbb8b550efb412ab0da56dc23e1a7269e6"
        },
        "date": 1796667418174,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1672.5241210937502,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1608.18134765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1359.047265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.0328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 43.756640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.09560546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.3087890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.09208984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.00712890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.02978515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.37431640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 900.32392578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 231.6400390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 945.87001953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 227.76962890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 571.8650390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 56.4021484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 514.48623046875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 560.88408203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 55.4251953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1642.03994140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 983.289453125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "12c4002088ef7dc99c5d327f6095f85915a85b2d",
          "message": "Bump aws-actions/configure-aws-credentials from 6.3.0 to 6.3.1 (#2086)\n\nBumps\n[aws-actions/configure-aws-credentials](https://github.com/aws-actions/configure-aws-credentials)\nfrom 6.3.0 to 6.3.1.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/releases\">aws-actions/configure-aws-credentials's\nreleases</a>.</em></p>\n<blockquote>\n<h2>v6.3.1</h2>\n<h2><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/compare/v6.3.0...v6.3.1\">6.3.1</a>\n(2026-11-25)</h2>\n<h3>Bug Fixes</h3>\n<ul>\n<li>abort proxied requests when CONNECT does not return HTTP 200 (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2037\">#2037</a>)\n(<a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/f9f13dcf7f3201e964ea61246bdc67dbd587c335\">f9f13dc</a>)</li>\n</ul>\n</blockquote>\n</details>\n<details>\n<summary>Changelog</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/blob/main/CHANGELOG.md\">aws-actions/configure-aws-credentials's\nchangelog</a>.</em></p>\n<blockquote>\n<h1>Changelog</h1>\n<p>All notable changes to this project will be documented in this file.\nSee <a\nhref=\"https://github.com/conventional-changelog/standard-version\">standard-version</a>\nfor commit guidelines.</p>\n<h2><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/compare/v6.3.1...v6.3.2\">6.3.2</a>\n(2026-11-30)</h2>\n<h3>Bug Fixes</h3>\n<ul>\n<li>explictly disabling using existing creds works now (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2047\">#2047</a>)\n(<a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/ba75ef8845e118a89b467015713752e35b644c4a\">ba75ef8</a>)</li>\n</ul>\n<h2><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/compare/v6.3.0...v6.3.1\">6.3.1</a>\n(2026-11-25)</h2>\n<h3>Bug Fixes</h3>\n<ul>\n<li>abort proxied requests when CONNECT does not return HTTP 200 (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2037\">#2037</a>)\n(<a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/f9f13dcf7f3201e964ea61246bdc67dbd587c335\">f9f13dc</a>)</li>\n</ul>\n<h2><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/compare/v6.2.4...v6.3.0\">6.3.0</a>\n(2026-09-11)</h2>\n<h3>Features</h3>\n<ul>\n<li>add translate-env-variables option (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/1961\">#1961</a>)\n(<a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/57b83659c2db2eb3b9c655186bef9a6a8f6620cb\">57b8365</a>)</li>\n</ul>\n<h2><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/compare/v6.2.3...v6.2.4\">6.2.4</a>\n(2026-08-31)</h2>\n<h3>Bug Fixes</h3>\n<ul>\n<li>account-ids handling, mask proxy as secret in logs (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/1943\">#1943</a>)\n(<a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/aa6526434b08748f8776b29964e3f1f5d90e7b63\">aa65264</a>)</li>\n<li>skip backoff sleep after the final retryAndBackoff attempt (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/1937\">#1937</a>)\n(<a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/3852440c21363386b7b790605685d08a7c1a4876\">3852440</a>)</li>\n</ul>\n<h2><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/compare/v6.2.2...v6.2.3\">6.2.3</a>\n(2026-07-22)</h2>\n<h3>Bug Fixes</h3>\n<ul>\n<li>attach git credentials before Tag Major Version push (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/1877\">#1877</a>)\n(<a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/9ae780b171afa8c5a3a6a2d154a765b709492482\">9ae780b</a>)</li>\n<li>PackedPolicyTooLarge detection in STS tags (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/1899\">#1899</a>)\n(<a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/fa8d6a57bbf44b34439fb080bbdadc7c92c285eb\">fa8d6a5</a>)</li>\n</ul>\n<h2><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/compare/v6.2.1...v6.2.2\">6.2.2</a>\n(2026-07-07)</h2>\n<h3>Miscellaneous Chores</h3>\n<ul>\n<li>release 6.2.2 (<a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/d01d678e65d6d2bd9d5ca7a95d6f07b00e25f2c2\">d01d678</a>)</li>\n</ul>\n<h2><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/compare/v6.2.0...v6.2.1\">6.2.1</a>\n(2026-06-26)</h2>\n<!-- raw HTML omitted -->\n</blockquote>\n<p>... (truncated)</p>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/45666896f5d8e0f10ae255413f3a4cdd03bdc8f5\"><code>4566689</code></a>\nchore(main): release 6.3.1 (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2044\">#2044</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/604a2754b2866353c394126ba7c532f28a7a8a60\"><code>604a275</code></a>\nchore(deps-dev): bump the vitest group across 1 directory with 2 updates\n(<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2038\">#2038</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/09f23a7abf4e3ff55c190bc8150f60c1177ea7c2\"><code>09f23a7</code></a>\nchore: Update dist</li>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/fcf719e8b6632e4f28e4f3837971ea7ec77e460b\"><code>fcf719e</code></a>\nchore(deps): bump <code>@​aws-sdk/client-sts</code> from 3.1164.0 to\n3.1175.0 (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2042\">#2042</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/27ebcfae2040c52c116ad46b3563d949a90bdb4c\"><code>27ebcfa</code></a>\nchore(deps-dev): bump <code>@​biomejs/biome</code> from 2.6.6 to 2.6.8\n(<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2040\">#2040</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/aa4ab60741bfeccae87e7d8fadd2a5ca8fb576ae\"><code>aa4ab60</code></a>\nchore: Update dist</li>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/af12814245b5079c20e3ff44dc71d8255444aeb4\"><code>af12814</code></a>\nchore(deps-dev): bump <code>@​aws-sdk/credential-provider-env</code> (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2039\">#2039</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/c75b23c2a1a560c190e6fb61e218e0417bcb8538\"><code>c75b23c</code></a>\nchore(deps-dev): bump memfs from 4.80.0 to 4.80.1 (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2036\">#2036</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/7466f1e7de7e9bb6bcb2019e5a88f017ec425060\"><code>7466f1e</code></a>\nchore: Update dist</li>\n<li><a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/commit/8db220dc0479cf8d0a2206a21e437e913b9d0b29\"><code>8db220d</code></a>\nchore(deps): bump basic-ftp and proxy-agent (<a\nhref=\"https://redirect.github.com/aws-actions/configure-aws-credentials/issues/2046\">#2046</a>)</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/aws-actions/configure-aws-credentials/compare/e1253824e5c10ff9df46874f81ed3ec929e19cfd...45666896f5d8e0f10ae255413f3a4cdd03bdc8f5\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=aws-actions/configure-aws-credentials&package-manager=github_actions&previous-version=6.3.0&new-version=6.3.1)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-07T16:21:37Z",
          "tree_id": "c4886b30c49d2d42e5a08f55fe7e30d538e1d3be",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/12c4002088ef7dc99c5d327f6095f85915a85b2d"
        },
        "date": 1796671002501,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1678.2356445312498,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1639.5537109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1347.2201171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.06953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 43.011328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 7.93544921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.4794921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.14208984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.06240234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 1.94150390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.83583984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1000.940625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 230.86552734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 991.32978515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 234.615234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 622.22451171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 58.9857421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 548.55849609375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 537.08154296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 58.03046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1419.30966796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1169.33515625,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "57131b160b7c855e3815bac150c794e62a620c35",
          "message": "Bump taiki-e/install-action from 2.90.8 to 2.90.11 (#2085)\n\nBumps\n[taiki-e/install-action](https://github.com/taiki-e/install-action) from\n2.90.8 to 2.90.11.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/taiki-e/install-action/releases\">taiki-e/install-action's\nreleases</a>.</em></p>\n<blockquote>\n<h2>2.90.11</h2>\n<ul>\n<li>\n<p>Update <code>vacuum@latest</code> to 0.43.0.</p>\n</li>\n<li>\n<p>Update <code>uv@latest</code> to 0.13.10.</p>\n</li>\n<li>\n<p>Update <code>kache@latest</code> to 2.3.1.</p>\n</li>\n<li>\n<p>Update <code>cargo-auditable@latest</code> to 0.7.8.</p>\n</li>\n</ul>\n<h2>2.90.10</h2>\n<ul>\n<li>Update <code>sccache@latest</code> to 0.20.1.</li>\n</ul>\n<h2>2.90.9</h2>\n<ul>\n<li>\n<p>Update <code>zizmor@latest</code> to 1.33.1.</p>\n</li>\n<li>\n<p>Update <code>vacuum@latest</code> to 0.42.3.</p>\n</li>\n<li>\n<p>Update <code>sccache@latest</code> to 0.20.0.</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.11.14.</p>\n</li>\n<li>\n<p>Update <code>kingfisher@latest</code> to 2.20.0.</p>\n</li>\n<li>\n<p>Update <code>kache@latest</code> to 2.3.0.</p>\n</li>\n<li>\n<p>Update <code>grcov@latest</code> to 0.10.9.</p>\n</li>\n<li>\n<p>Update <code>cosign@latest</code> to 3.1.5.</p>\n</li>\n<li>\n<p>Update <code>cargo-xwin@latest</code> to 0.24.1.</p>\n</li>\n<li>\n<p>Update <code>cargo-minimal-versions@latest</code> to 0.1.39.</p>\n</li>\n<li>\n<p>Update <code>cargo-deny@latest</code> to 0.22.1.</p>\n</li>\n<li>\n<p>Update <code>cargo-binstall@latest</code> to 1.28.0.</p>\n</li>\n<li>\n<p>Update <code>biome@latest</code> to 2.6.9.</p>\n</li>\n</ul>\n</blockquote>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/073e1fd0bc889c9aee68dbaaa927cde1b5653a83\"><code>073e1fd</code></a>\nRelease 2.90.11</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/8b0d39c79c74471095a8e5a5879cf32919c4f3ee\"><code>8b0d39c</code></a>\nUpdate <code>vacuum@latest</code> to 0.43.0</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/c2eed017b05ad9033c794ec0236ec608044f9c57\"><code>c2eed01</code></a>\nUpdate <code>uv@latest</code> to 0.13.10</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/fb2ce747aa2188c13da5b9cab4eea990449f5e35\"><code>fb2ce74</code></a>\nUpdate protoc-gen-connect-openapi manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/7e86e3d812a903f839af92a5eee32ba0a4670e12\"><code>7e86e3d</code></a>\nUpdate prek manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/369605c37b16a9f9f1b7907cbcc6f081b5a0b83d\"><code>369605c</code></a>\nUpdate <code>kache@latest</code> to 2.3.1</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/b3237f2b8c2d5eeb2c19a468b24daecd4f292bc3\"><code>b3237f2</code></a>\nUpdate d2 manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/3a16dc846f40d0e4361701aa4973077afa120e97\"><code>3a16dc8</code></a>\nUpdate cosign manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/7fb958c370f6ec1ad9e7343e5b070a5037f54224\"><code>7fb958c</code></a>\nUpdate cargo-xwin manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/c88f03f9c3755dd73a72c17e83c4271ca07eb4eb\"><code>c88f03f</code></a>\nUpdate cargo-crap manifest</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/taiki-e/install-action/compare/v2.90.8...v2.90.11\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=taiki-e/install-action&package-manager=github_actions&previous-version=2.90.8&new-version=2.90.11)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-07T16:24:12Z",
          "tree_id": "7b0e2d58957d24f7454e6b5c9d1713027399bffd",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/57131b160b7c855e3815bac150c794e62a620c35"
        },
        "date": 1796674083915,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1693.81953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1647.1916015625002,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1339.8791015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.1974609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 42.56943359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 7.8962890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.02509765625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.05576171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 10.90966796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 1.96337890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.59814453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 976.4650390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 234.83046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 959.23701171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 231.03330078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 591.59775390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 58.709765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 601.6103515625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 550.79140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 58.39091796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1655.13740234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 962.978125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "9ee473f55285e719d754cda3e274010986e9c2b0",
          "message": "Bump EmbarkStudios/cargo-deny-action from 2.1.3 to 2.1.5 (#2084)\n\nBumps\n[EmbarkStudios/cargo-deny-action](https://github.com/embarkstudios/cargo-deny-action)\nfrom 2.1.3 to 2.1.5.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/embarkstudios/cargo-deny-action/releases\">EmbarkStudios/cargo-deny-action's\nreleases</a>.</em></p>\n<blockquote>\n<h2>Release 2.1.5 - cargo-deny 0.22.2</h2>\n<h3>Fixed</h3>\n<ul>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/929\">PR#929</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/935\">#935</a>\nby performing additional validation when parsing\n<code>PackageSpec</code>.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/929\">PR#929</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/936\">#935</a>\nby rejecting cannot-be-a-base URLs instead of panicking.</li>\n</ul>\n<h2>Release 2.1.4 - cargo-deny 0.22.1</h2>\n<h3>Fixed</h3>\n<ul>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/929\">PR#929</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/926\">#926</a>\nby ensuring <code>unsound</code> and <code>unmaintained</code>\nadvisories were correctly emitted according to the configuration,\npreviously, if a workspace had multiple versions of a crate that an\nadvisory applied to, if an earlier semver was not emitted due its scope,\na later version that <em>should</em> have been emitted due to its scope\nwould have been skipped completely.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/930\">PR#930</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/928\">#928</a>\nby always emitting the same exit code regardless of the format of the\noutput.</li>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/933\">PR#933</a>\nresolved <a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/694\">#694</a>\nby not incorrectly marking workspace dependencies as unused when using\n<a\nhref=\"https://doc.rust-lang.org/cargo/reference/source-replacement.html\">source\nreplacement</a>.</li>\n</ul>\n<h3>Added</h3>\n<ul>\n<li><a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/pull/934\">PR#934</a>\nadded the <code>patched</code> diagnostic and\n<code>advisories.patched</code> configuration which emits a warning or\nerror diagnostic when an ignored advisory has patch available that is\nsemver compatible with all of the dependents in the workspace, resolving\n<a\nhref=\"https://redirect.github.com/EmbarkStudios/cargo-deny/issues/931\">#931</a>.</li>\n</ul>\n</blockquote>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/EmbarkStudios/cargo-deny-action/commit/bb119f768ea239e765aeaef5769558d4f21213aa\"><code>bb119f7</code></a>\nBump to 0.22.2</li>\n<li><a\nhref=\"https://github.com/EmbarkStudios/cargo-deny-action/commit/81891abc19297b21343b15ef67dc61e4aea74fda\"><code>81891ab</code></a>\nBump to 0.22.1</li>\n<li>See full diff in <a\nhref=\"https://github.com/embarkstudios/cargo-deny-action/compare/17aeb3c839e42274e2b8adf721c8c65edfdc74dd...bb119f768ea239e765aeaef5769558d4f21213aa\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=EmbarkStudios/cargo-deny-action&package-manager=github_actions&previous-version=2.1.3&new-version=2.1.5)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-07T18:01:02Z",
          "tree_id": "53d61eded5d998297b410ecbdbc6e5667686c240",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/9ee473f55285e719d754cda3e274010986e9c2b0"
        },
        "date": 1796679759211,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1707.66904296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1660.07978515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1365.6423828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.27294921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 42.74833984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.72939453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.35703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.0587890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 10.99677734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.16416015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.47265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1010.24375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 239.83798828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1037.38662109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 235.8794921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 638.60537109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 57.44736328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 578.666796875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 568.15,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 57.968359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1471.8318359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 993.55556640625,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "87494144+tadiwa-aizen@users.noreply.github.com",
            "name": "Tadiwa Magwenzi",
            "username": "tadiwa-aizen"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2c1d413800a44a4757c5e98f95b1b436406678c8",
          "message": "Cap the default S3 client event loop count with the CRT's static default (#2083)\n\nMountpoint's S3 client creates an event loop group for its network\nconnections. With no thread count set, it gets one thread per two vCPUs.\nOn a 384-vCPU instance that's 192.\n\nThe CRT (aws-c-s3) then creates a second group for streaming response\nbodies. It copies the first group's count\n([`s3_client.c`](https://github.com/awslabs/aws-c-s3/blob/bc923d67e7aa85fa715c46bd95c0c5711148873c/source/s3_client.c#L987-L1003)),\nso it's 192 too, for a total of 384.\n\n**This change caps our event loop group at 96. Because the second group\ncopies it, that one becomes 96 as well.**\n\nSo on a 384-vCPU instance, the total threads go from **384 to 192** (our\nevent loop group has 96 and the CRT's copy also has 96).\n\nTesting\n\nWe tested this branch against `main` on c8ib.96xlarge instances with 384\nvCPUs and saw 14-22% less Mountpoint CPU per Gbps, while maintaining or\nslightly improving throughput.\n\n### Does this change impact existing behavior?\n\nNo breaking changes.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nYes, added entries under `Unreleased` in `mountpoint-s3/CHANGELOG.md`,\n`mountpoint-s3-client/CHANGELOG.md` and\n`mountpoint-s3-crt/CHANGELOG.md`. No version change is needed, because\nall three crates are already bumped on `main`.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Tadiwa Magwenzi <tadiwaom@amazon.com>",
          "timestamp": "2026-12-09T00:10:32Z",
          "tree_id": "eb6033b540c09a5a9b17a812ca8f11154d42fc5d",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/2c1d413800a44a4757c5e98f95b1b436406678c8"
        },
        "date": 1796786023555,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1701.7733398437501,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1630.1862304687502,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1366.6712890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.55810546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 43.4990234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.5353515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 43.56845703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.2109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.253515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.08193359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.29208984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1024.3220703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 235.3552734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1007.02138671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 234.33955078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 611.32666015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.0669921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 581.14677734375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 488.50546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 58.10166015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1645.3853515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1104.6013671875,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "alexpax@amazon.co.uk",
            "name": "Alessandro Passaro",
            "username": "passaro"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fbf7bb3c41b471177fbd31ded9e6a968f6ef19f5",
          "message": "Abandon a cancelled reservation served concurrently with its cancellation (#2092)\n\nA queued buffer reservation could resolve to a buffer even though it was\ncancelled while queued. The allocation queue checks for cancellation\nbefore it allocates. A cancellation that landed between the check and\nthe allocation went unnoticed. The reservation was then served.\n\n- `get_buffer_async` checks the cancellation token after the wait,\nwhatever the queue returned. It drops a buffer delivered for a cancelled\nreservation and resolves to `Err(Cancellation)`.\n\nThis fixes the intermittent failure of\n`test_cancelled_reservation_abandoned_without_allocating`. A pass of the\npending-allocation thread, which the maintenance thread triggers every\nmillisecond under memory pressure, could serve the cancelled request\nwith the buffer that the test freed for the request queued behind it.\n\n### Does this change impact existing behavior?\n\nNo breaking change. A cancelled reservation that the pool served\nconcurrently with its cancellation now resolves to `Err(Cancellation)`\ninstead of a buffer. The CRT had already cancelled its request and\ndiscarded that buffer anyway.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. The change is internal to the memory pool and has no user-visible\neffect.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-12-09T13:01:46Z",
          "tree_id": "57c7f13bfe383f0d3963319dc47862d53a81d592",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/fbf7bb3c41b471177fbd31ded9e6a968f6ef19f5"
        },
        "date": 1796830078177,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1695.524609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1617.1856445312499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1356.6286132812502,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 9.08974609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 45.22861328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.94619140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 44.25478515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.09052734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.0505859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.18642578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.942578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1036.528515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 239.32880859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1002.2623046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 238.26357421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 657.2375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 59.411328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 604.51904296875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 559.1970703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 59.7162109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1558.3572265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 954.53310546875,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "5381483+muddyfish@users.noreply.github.com",
            "name": "Simon Beal",
            "username": "muddyfish"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "73000e807f5fec5f2fed039fcb3b69d4901bad18",
          "message": "Update changelogs to prepare v1.26.0 release (#2096)\n\nUpdate the changelogs to prepare for v1.26.0 release\n\n- Update version number to v1.26.0\n- Move AL2023 build process to the top of the changelog\n- Add a few missing changelog items\n\n### Does this change impact existing behavior?\n\nNo\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Simon Beal <simobeal@amazon.com>",
          "timestamp": "2026-12-10T11:26:33Z",
          "tree_id": "8db1dcfc5f0261edc00b588b5ba5ea22a2e3a98c",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/73000e807f5fec5f2fed039fcb3b69d4901bad18"
        },
        "date": 1796910647558,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1680.936328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1651.63056640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1375.2838867187502,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.60419921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 43.602734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.75244140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.83291015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.20400390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.1728515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.3767578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.9576171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1083.75322265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 241.662109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1066.29912109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 240.6982421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 589.78203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.07841796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 624.7509765625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 513.0787109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 59.11767578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1609.97392578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 964.4974609375,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "5381483+muddyfish@users.noreply.github.com",
            "name": "Simon Beal",
            "username": "muddyfish"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b236dab73de2c8bc5a18f21923fd05f0bb7e829e",
          "message": "Fix the file dates in the DEB package (#2097)\n\nFix file dates in .deb package in relase\n\n### Does this change impact existing behavior?\n\nChanges DEB package to use dates correctly.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo.\n\n### Testing\n```\nar p \"mount-s3-1.26.0+unofficial-x86_64.deb\" data.tar.xz | tar tJv --full-time\n\ndrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./\ndrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./opt/\ndrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./opt/aws/\ndrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./opt/aws/mountpoint-s3/\n-rw-r--r-- 0/0           10142 2026-12-11 15:26:45 ./opt/aws/mountpoint-s3/LICENSE\n-rw-r--r-- 0/0              67 2026-12-11 15:26:45 ./opt/aws/mountpoint-s3/NOTICE\n-rw-r--r-- 0/0          384686 2026-12-11 15:26:45 ./opt/aws/mountpoint-s3/THIRD_PARTY_LICENSES\n-rw-r--r-- 0/0              17 2026-12-11 15:26:45 ./opt/aws/mountpoint-s3/VERSION\ndrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./opt/aws/mountpoint-s3/bin/\n-rwxr-xr-x 0/0        68049504 2026-12-11 15:26:45 ./opt/aws/mountpoint-s3/bin/mount-s3\ndrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./usr/\ndrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./usr/bin/\nlrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./usr/bin/mount-s3 -> /opt/aws/mountpoint-s3/bin/mount-s3\ndrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./usr/sbin/\nlrwxr-xr-x 0/0               0 2026-12-11 15:26:45 ./usr/sbin/mount.mount-s3 -> /opt/aws/mountpoint-s3/bin/mount-s3\n```\n\nIn v1.26.0 release:\n```\nar p \"mount-s3-1.26.0-x86_64.deb\" data.tar.xz | tar tJv --full-time\ndrwxr-xr-x 0/0               0 -9223372036854775808 ./\ndrwxr-xr-x 0/0               0 -9223372036854775808 ./opt/\ndrwxr-xr-x 0/0               0 -9223372036854775808 ./opt/aws/\ndrwxr-xr-x 0/0               0 -9223372036854775808 ./opt/aws/mountpoint-s3/\n-rw-r--r-- 0/0           10142 -9223372036854775808 ./opt/aws/mountpoint-s3/LICENSE\n-rw-r--r-- 0/0              67 -9223372036854775808 ./opt/aws/mountpoint-s3/NOTICE\n-rw-r--r-- 0/0          384686 -9223372036854775808 ./opt/aws/mountpoint-s3/THIRD_PARTY_LICENSES\n-rw-r--r-- 0/0               6 -9223372036854775808 ./opt/aws/mountpoint-s3/VERSION\ndrwxr-xr-x 0/0               0 -9223372036854775808 ./opt/aws/mountpoint-s3/bin/\n-rwxr-xr-x 0/0        68049504 -9223372036854775808 ./opt/aws/mountpoint-s3/bin/mount-s3\ndrwxr-xr-x 0/0               0 -9223372036854775808 ./usr/\ndrwxr-xr-x 0/0               0 -9223372036854775808 ./usr/bin/\nlrwxr-xr-x 0/0               0 -9223372036854775808 ./usr/bin/mount-s3 -> /opt/aws/mountpoint-s3/bin/mount-s3\ndrwxr-xr-x 0/0               0 -9223372036854775808 ./usr/sbin/\nlrwxr-xr-x 0/0               0 -9223372036854775808 ./usr/sbin/mount.mount-s3 -> /opt/aws/mountpoint-s3/bin/mount-s3\n```\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Simon Beal <simobeal@amazon.com>",
          "timestamp": "2026-12-14T09:18:28Z",
          "tree_id": "69802ebcc957f7f628202671a8487e4f70becfa3",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/b236dab73de2c8bc5a18f21923fd05f0bb7e829e"
        },
        "date": 1797248397704,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1655.9783203124998,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1601.33173828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1389.0958984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 9.29404296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 44.25751953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 9.35234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 43.78173828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.13076171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.4474609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.31181640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.08193359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1080.9244140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 245.1232421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1058.9306640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 246.26572265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 674.9783203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.47255859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 620.15458984375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 575.7986328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 59.401171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1564.55322265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1057.433984375,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "alexpax@amazon.co.uk",
            "name": "Alessandro Passaro",
            "username": "passaro"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "783b659a3ebec8beb454e604536b702eb6a6f50a",
          "message": "Update ecdsa to 0.17.1 (#2102)\n\nUpdate `ecdsa` to 0.17.1 in `Cargo.lock`. Version 0.17.0 is yanked, and\n`cargo deny` fails on its advisory\n[RUSTSEC-2026-0675](https://rustsec.org/advisories/RUSTSEC-2026-0675).\n`ecdsa` comes in through `aws-sigv4`, which only the tests use.\n\n### Does this change impact existing behavior?\n\nNo. Only `Cargo.lock` changes, for a dependency of the tests.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. The crates and the `mount-s3` binary don't depend on `ecdsa`.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-12-14T15:44:30Z",
          "tree_id": "634319de05b4a59a17a3c330bd793683294ec514",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/783b659a3ebec8beb454e604536b702eb6a6f50a"
        },
        "date": 1797271634795,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1687.306640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1628.2228515625002,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1326.08046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.49677734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 42.9560546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.2486328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.14482421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.16875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.105859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.03095703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.02626953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 999.52490234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 235.9490234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1002.596875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 234.64169921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 618.33515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 57.9630859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 619.92783203125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 557.827734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 56.99921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1413.020703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1071.82392578125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "5381483+muddyfish@users.noreply.github.com",
            "name": "Simon Beal",
            "username": "muddyfish"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cca6bb605f261f505b8d8bb443841b362656dffe",
          "message": "Add binaries section to the draft GitHub release notes (#2098)\n\nAdd the binaries section to the draft GitHub release notes.\n\nBefore, we copied this manually from the release task which we've now\nremoved. The locations for new downloads is template-able so this PR\nadds the template we use.\n\n### Does this change impact existing behavior?\n\nNo\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Simon Beal <simobeal@amazon.com>",
          "timestamp": "2026-12-14T16:04:29Z",
          "tree_id": "d12012685e598cde8b5b114836416ff583db6c52",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/cca6bb605f261f505b8d8bb443841b362656dffe"
        },
        "date": 1797273258310,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1659.43671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1611.2251953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1334.74111328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.89951171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 44.0326171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.8162109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 40.165625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.0169921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 10.72666015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.14267578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.059765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1016.4419921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 237.27451171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 996.0884765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 238.02939453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 582.74677734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.04501953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 593.4505859375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 557.6783203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 58.286328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1611.71796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 967.35810546875,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "72558541+alicodezx@users.noreply.github.com",
            "name": "Ali Muhammad Sachwani",
            "username": "alicodezx"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "db1e4a00d24cffb7b0a355fe948a3cc90b0d9d06",
          "message": "Fix dead fuser fork branch link in mountpoint-s3-fuser README (#2108)\n\nThe \"Fork Maintenance\" section of `mountpoint-s3-fuser/README.md` says\nthe fork lives in the `fuser/fork` branch, but the link points to\n`tree/main/vendor/fuser`, which no longer exists (the fork is now\nvendored as `mountpoint-s3-fuser/`), so it returns 404. The link now\npoints to the branch the sentence names:\nhttps://github.com/awslabs/mountpoint-s3/tree/fuser/fork.\n\n### Does this change impact existing behavior?\n\nNo, README only.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo, documentation link only; nothing user-facing changes.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Ali Muhammad <72558541+alicodezx@users.noreply.github.com>",
          "timestamp": "2026-12-18T13:32:06Z",
          "tree_id": "1cfa820f812e3a7abd4ebe4d3f366c3b5eec8c52",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/db1e4a00d24cffb7b0a355fe948a3cc90b0d9d06"
        },
        "date": 1797609509678,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1703.20263671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1648.1875976562499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1394.95830078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.278515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 43.233984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.07578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 42.95263671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.1833984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.399609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 1.97294921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.15625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1075.95048828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 238.2607421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1059.2716796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 235.22236328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 652.97626953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.18466796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 634.7880859375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 537.214453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 59.63544921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1399.46748046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 968.921875,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "6f7ffd3d74b6175188b887eecfb94522a7a31b37",
          "message": "Bump taiki-e/install-action from 2.90.11 to 2.91.1 (#2114)\n\nBumps\n[taiki-e/install-action](https://github.com/taiki-e/install-action) from\n2.90.11 to 2.91.1.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/taiki-e/install-action/releases\">taiki-e/install-action's\nreleases</a>.</em></p>\n<blockquote>\n<h2>2.91.1</h2>\n<ul>\n<li>\n<p>Update <code>uv@latest</code> to 0.13.14.</p>\n</li>\n<li>\n<p>Update <code>mdbook-d2@latest</code> to 0.3.11.</p>\n</li>\n</ul>\n<h2>2.91.0</h2>\n<ul>\n<li>\n<p>Fix an issue where the <code>oxfmt</code> version was referenced with\nthe <code>oxlint</code> version instead of the <code>oxfmt</code>\nversion. (<a\nhref=\"https://redirect.github.com/taiki-e/install-action/pull/2081\">#2081</a>,\nthanks <a\nhref=\"https://github.com/rami3l\"><code>@​rami3l</code></a>)</p>\n</li>\n<li>\n<p>Update <code>oxfmt@latest</code> to 0.82.0.</p>\n</li>\n<li>\n<p>Update <code>tombi@latest</code> to 1.12.0.</p>\n</li>\n<li>\n<p>Update <code>rclone@latest</code> to 1.76.1.</p>\n</li>\n<li>\n<p>Update <code>protoc@latest</code> to 3.37.0.</p>\n</li>\n<li>\n<p>Update <code>d2@latest</code> to 0.11.0.</p>\n</li>\n<li>\n<p>Update <code>cargo-hack@latest</code> to 0.6.48.</p>\n</li>\n</ul>\n<h2>2.90.19</h2>\n<ul>\n<li>\n<p>Work around <a\nhref=\"https://redirect.github.com/actions/runner-images/issues/15504\">GitHub\nActions runner issue that <code>unzip</code> command sometimes\nunavailable</a> by using <code>7z</code>. (<a\nhref=\"https://redirect.github.com/taiki-e/install-action/pull/2080\">#2080</a>)</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.12.6.</p>\n</li>\n</ul>\n<h2>2.90.18</h2>\n<ul>\n<li>\n<p>Update <code>kingfisher@latest</code> to 2.22.0.</p>\n</li>\n<li>\n<p>Update <code>dprint@latest</code> to 0.66.3.</p>\n</li>\n</ul>\n<h2>2.90.17</h2>\n<ul>\n<li>\n<p>Update <code>prek@latest</code> to 0.6.1.</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.12.5.</p>\n</li>\n<li>\n<p>Update <code>martin@latest</code> to 2.1.0.</p>\n</li>\n<li>\n<p>Update <code>kingfisher@latest</code> to 2.21.0.</p>\n</li>\n<li>\n<p>Update <code>kache@latest</code> to 2.5.1.</p>\n</li>\n<li>\n<p>Update <code>dprint@latest</code> to 0.66.2.</p>\n</li>\n<li>\n<p>Update <code>cargo-vet@latest</code> to 0.10.4.</p>\n</li>\n<li>\n<p>Update <code>cargo-tarpaulin@latest</code> to 0.38.1.</p>\n</li>\n<li>\n<p>Update <code>cargo-llvm-cov@latest</code> to 0.9.4.</p>\n</li>\n</ul>\n<h2>2.90.16</h2>\n<!-- raw HTML omitted -->\n</blockquote>\n<p>... (truncated)</p>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/062d82859d20a0f57c83c675991076a8024f2d02\"><code>062d828</code></a>\nRelease 2.91.1</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/0606ed6fbda656ce1ff3fe8d96e9f5bfa6973a7b\"><code>0606ed6</code></a>\nUpdate mise manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/066f068bdd36250bbe9e38213ae68443aa71bdc2\"><code>066f068</code></a>\nUpdate <code>uv@latest</code> to 0.13.14</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/8fa7a8578628fcf67caa3c3dd5ecbdd7662672ed\"><code>8fa7a85</code></a>\nUpdate <code>mdbook-d2@latest</code> to 0.3.11</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/2043f08db94444fab578425570c356c4765df8da\"><code>2043f08</code></a>\nUpdate cargo-vet manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/6b1983e84476c97f6b18dcdbcd440e2c7b9cb579\"><code>6b1983e</code></a>\nRelease 2.91.0</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/cb6b54ad9db09ae337424ff21b63f140cfe33b00\"><code>cb6b54a</code></a>\nUpdate changelog</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/fc2700f75a9005c0e30e2195a158e5341bc9ff5e\"><code>fc2700f</code></a>\nFix release detection for <code>oxfmt</code> (<a\nhref=\"https://redirect.github.com/taiki-e/install-action/issues/2081\">#2081</a>)</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/13b45758d72ad3d1b853ee13e613a7457a108a0b\"><code>13b4575</code></a>\nUpdate uv manifest</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/b4aef5d2b6f8148840fd10544fe51c804d8d2084\"><code>b4aef5d</code></a>\nUpdate <code>tombi@latest</code> to 1.12.0</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/taiki-e/install-action/compare/v2.90.11...v2.91.1\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=taiki-e/install-action&package-manager=github_actions&previous-version=2.90.11&new-version=2.91.1)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-21T10:15:11Z",
          "tree_id": "a96984111188c4593ad4a7a6a6003531d01de658",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/6f7ffd3d74b6175188b887eecfb94522a7a31b37"
        },
        "date": 1797856825810,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1679.2333007812501,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1640.7404296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1329.63974609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.90048828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 44.3283203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.9693359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 43.46787109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.06513671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.4017578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.1724609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 10.7677734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1069.13427734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 247.6072265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1034.24951171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 245.7455078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 668.0009765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.08173828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 616.717578125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 548.865625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 59.611328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1414.6068359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1004.0388671875,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0476eae43311c9c83a8cf9d8f9be65fd8974858f",
          "message": "Bump aws-actions/amazon-ecr-login from 2.2.0 to 2.2.1 (#2113)\n\nBumps\n[aws-actions/amazon-ecr-login](https://github.com/aws-actions/amazon-ecr-login)\nfrom 2.2.0 to 2.2.1.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/releases\">aws-actions/amazon-ecr-login's\nreleases</a>.</em></p>\n<blockquote>\n<h2>v2.2.1</h2>\n<p>See the <a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/blob/HEAD/CHANGELOG.md\">changelog</a>\nfor details about the changes included in this release.</p>\n</blockquote>\n</details>\n<details>\n<summary>Changelog</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/blob/main/CHANGELOG.md\">aws-actions/amazon-ecr-login's\nchangelog</a>.</em></p>\n<blockquote>\n<h1>Changelog</h1>\n<p>All notable changes to this project will be documented in this file.\nSee <a\nhref=\"https://github.com/conventional-changelog/standard-version\">standard-version</a>\nfor commit guidelines.</p>\n<h3><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/compare/v2.2.0...v2.2.1\">2.2.1</a>\n(2026-12-09)</h3>\n<h3>Bug Fixes</h3>\n<ul>\n<li>reject non-200 proxy CONNECT responses (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1486\">#1486</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/2ded031ca84311115c81edcd9801ce1c28f0169b\">2ded031</a>)</li>\n</ul>\n<h3>Dependency Updates</h3>\n<ul>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1164.0 to 3.1169.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1431\">#1431</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/f1f9b964fef1281c00010b0fb70af885ac918eed\">f1f9b96</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1169.0 to 3.1175.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1452\">#1452</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/5e2303be8c0aa543a4a66cfed3ef5b1ebbebccbb\">5e2303b</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1175.0 to 3.1179.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1465\">#1465</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/04bea41c49cb039a51513f977b2b34e0dd54c277\">04bea41</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1179.0 to 3.1185.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1488\">#1488</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/f701bc33b26870dc2b2e5f67160363a89a5eba1a\">f701bc3</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1164.0 to 3.1169.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1429\">#1429</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/979f84ccfaeb68bfe2fb027d4c38c99d00e4f37c\">979f84c</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1169.0 to 3.1175.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1451\">#1451</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/1e9234b81fac1b4101f77f5178abad8bae934c39\">1e9234b</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1175.0 to 3.1179.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1467\">#1467</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/36f512e2bc55a6de0a1798a80e488fce2d9cd6d6\">36f512e</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr-public</code>\nfrom 3.1179.0 to 3.1185.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1490\">#1490</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/c0c8b17ef4a1cd4e322f8fac5a35694c0d8d01f3\">c0c8b17</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-signin</code>\nfrom 3.1165.0 to 3.1169.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1428\">#1428</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/2f26f8218a1c1ef94d4d156d3c38b61b95389ea0\">2f26f82</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-signin</code>\nfrom 3.1169.0 to 3.1175.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1450\">#1450</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/9117c397bc2981b4f5e36c26db76d99e21d5fbd3\">9117c39</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-signin</code>\nfrom 3.1175.0 to 3.1179.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1468\">#1468</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/4ad93b4e419f2a39d3d8650986d1c8a288e96470\">4ad93b4</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-signin</code>\nfrom 3.1179.0 to 3.1185.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1487\">#1487</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/ee9cf55d045d13446c78148525f034997853da51\">ee9cf55</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1430\">#1430</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/68e1f1a22aefa0ddd07fc0d4f249161806657177\">68e1f1a</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1449\">#1449</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/72e5c8298fd2a7de6d3f538235685bcbfc1d61d2\">72e5c82</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1464\">#1464</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/efdaf28bc64eb1d86a6c3510845e6ef3baa41e7c\">efdaf28</a>)</li>\n<li><strong>deps:</strong> bump\n<code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1489\">#1489</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/44000c59acc9314370f99f626076cbe5d4f38b9c\">44000c5</a>)</li>\n</ul>\n<h2><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/compare/v2.1.7...v2.2.0\">2.2.0</a>\n(2026-11-17)</h2>\n<h3>Features</h3>\n<ul>\n<li>add opt-in ECR global token support (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1424\">#1424</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/fe4daf009b3a8756356675025552d1922de0f046\">fe4daf0</a>)</li>\n</ul>\n<h3>Dependency Updates</h3>\n<ul>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1111.0 to 3.1116.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1253\">#1253</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/d77be086ce0f0b67e13bd993362f4129ac247feb\">d77be08</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1116.0 to 3.1121.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1273\">#1273</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/667cd9c4e7b65fd1b8418a61df3d9a22a71fc859\">667cd9c</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1121.0 to 3.1127.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1289\">#1289</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/b83c8245598562d141523c84f7368cea7984ee25\">b83c824</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1127.0 to 3.1131.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1305\">#1305</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/8a2bd4275a02ffeab057042a5c4d7c025b142c7b\">8a2bd42</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1131.0 to 3.1136.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1318\">#1318</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/34357e611212397a463ad581e57cefed6a4dc829\">34357e6</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1136.0 to 3.1141.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1333\">#1333</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/c97caf7b75298d22a260a2f1ecd009cd9c667a6a\">c97caf7</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1141.0 to 3.1146.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1346\">#1346</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/a0350f8254a7da575682aa6f3712e193b233f4b3\">a0350f8</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1146.0 to 3.1149.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1358\">#1358</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/5880ccb7cfda7ed3b4f0338a212dd46e01649ef6\">5880ccb</a>)</li>\n<li><strong>deps:</strong> bump <code>@​aws-sdk/client-ecr</code> from\n3.1149.0 to 3.1152.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1373\">#1373</a>)\n(<a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/b241197de40b19bf65f9895bbb7d6ddd5b4fe3ab\">b241197</a>)</li>\n</ul>\n<!-- raw HTML omitted -->\n</blockquote>\n<p>... (truncated)</p>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/4e2d8e39d7a39068ab482ed3757ebcfbe06f5e47\"><code>4e2d8e3</code></a>\nchore(release): 2.2.1</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/d8b5f04d79ee00ff2660dbcecb14d7cac512822a\"><code>d8b5f04</code></a>\nchore: Update dist (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1505\">#1505</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/c0c8b17ef4a1cd4e322f8fac5a35694c0d8d01f3\"><code>c0c8b17</code></a>\nchore(deps): bump <code>@​aws-sdk/client-ecr-public</code> from 3.1179.0\nto 3.1185.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1490\">#1490</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/0ee4e2627e59d459f4011c6f599804d24e135687\"><code>0ee4e26</code></a>\nchore: Update dist (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1501\">#1501</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/2ded031ca84311115c81edcd9801ce1c28f0169b\"><code>2ded031</code></a>\nfix: reject non-200 proxy CONNECT responses (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1486\">#1486</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/ee9cf55d045d13446c78148525f034997853da51\"><code>ee9cf55</code></a>\nchore(deps): bump <code>@​aws-sdk/client-signin</code> from 3.1179.0 to\n3.1185.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1487\">#1487</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/5080d321c6638476494fd2f8d34769d130f0be7f\"><code>5080d32</code></a>\nchore: Update dist (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1495\">#1495</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/a91f6305083f782d3f9d13081de0f9c8b872a670\"><code>a91f630</code></a>\nchore(deps-dev): bump globals from 17.14.0 to 17.15.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1491\">#1491</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/f701bc33b26870dc2b2e5f67160363a89a5eba1a\"><code>f701bc3</code></a>\nchore(deps): bump <code>@​aws-sdk/client-ecr</code> from 3.1179.0 to\n3.1185.0 (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1488\">#1488</a>)</li>\n<li><a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/commit/44000c59acc9314370f99f626076cbe5d4f38b9c\"><code>44000c5</code></a>\nchore(deps): bump <code>@​aws-sdk/credential-providers</code> (<a\nhref=\"https://redirect.github.com/aws-actions/amazon-ecr-login/issues/1489\">#1489</a>)</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/aws-actions/amazon-ecr-login/compare/7290e214a610b32bc0eef81748948b6d466a8783...4e2d8e39d7a39068ab482ed3757ebcfbe06f5e47\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=aws-actions/amazon-ecr-login&package-manager=github_actions&previous-version=2.2.0&new-version=2.2.1)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-21T10:16:47Z",
          "tree_id": "89a33b173e2f943f4cacc47c2310af8848c46c35",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/0476eae43311c9c83a8cf9d8f9be65fd8974858f"
        },
        "date": 1797858329803,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1693.6807617187499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1664.9384765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1356.88759765625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.615234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 44.741796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.45810546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 44.1921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.22919921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.64716796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.101953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.23125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1008.962890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 242.70048828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1041.100390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 238.1798828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 614.52158203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 59.40029296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 642.5951171875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 549.74775390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 60.35517578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1402.158984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 959.447265625,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "alexpax@amazon.co.uk",
            "name": "Alessandro Passaro",
            "username": "passaro"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "14f1e4568448c0bc8fc485e60c0e455e5519aa0b",
          "message": "Report the binary size on pull requests (#2093)\n\nReport the stripped size of `mount-s3` on every pull request.\n\n* Add a `binary-size` job that compares the stripped `mount-s3` of both\narchitectures with the latest release, in the job summary of every run.\n* On pull requests, also compare it with the base branch's latest build.\n* Comment on the pull request when the size changes by at least 1% from\nthe base branch.\n\nNote that size changes are only reported and do not fail the job.\n\nFor example, a pull request to `feature/sdk-m1` that adds 159 KiB gets\nthis table in its job summary:\n\n| Architecture | This build | `feature/sdk-m1` | Change from\n`feature/sdk-m1` | 1.25.0 | Change from 1.25.0 |\n|---|---|---|---|---|---|\n| x86_64 | 22.97 MiB | 22.82 MiB | +159.0 KiB (+0.68%) | 13.19 MiB |\n+9.78 MiB (+74.13%) |\n| aarch64 | 19.70 MiB | 19.57 MiB | +128.7 KiB (+0.64%) | 11.52 MiB |\n+8.18 MiB (+70.99%) |\n\nWith a change of at least 1%, the same table is posted as a comment. On\npushes, the table has the latest release's columns only, as for the\n1.26.0 commit on `main`:\n\n| Architecture | This build | 1.25.0 | Change from 1.25.0 |\n|---|---|---|---|\n| x86_64 | 13.17 MiB | 13.19 MiB | -29.5 KiB (-0.22%) |\n| aarch64 | 11.51 MiB | 11.52 MiB | -14.3 KiB (-0.12%) |\n\n### Does this change impact existing behavior?\n\nNo, CI only. Pull requests whose binary changes by at least 1% from the\nbase branch get a comment with the sizes.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-12-30T13:40:11Z",
          "tree_id": "c8d409be24e381c8472417d28edc4e82b187a673",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/14f1e4568448c0bc8fc485e60c0e455e5519aa0b"
        },
        "date": 1798646648549,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1752.9188476562501,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1710.77001953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1423.21865234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 9.06728515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 45.40390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.8939453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 44.88408203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.27060546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.65029296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.15458984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.4478515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1071.471875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 242.53701171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1082.1580078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 244.00693359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 651.07724609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 61.0908203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 661.60087890625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 593.11201171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 60.889453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1608.06806640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 985.19501953125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "0249112a472d03866549c618360a5a4a35c0da88",
          "message": "Bump astral-sh/setup-uv from 10.4.0 to 10.4.2 (#2099)\n\nBumps [astral-sh/setup-uv](https://github.com/astral-sh/setup-uv) from\n10.4.0 to 10.4.2.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/astral-sh/setup-uv/releases\">astral-sh/setup-uv's\nreleases</a>.</em></p>\n<blockquote>\n<h2>v10.4.2 🌈 Respect the mirror setting when selecting the version\nmanifest</h2>\n<h2>Changes</h2>\n<p>In v10.3.3 this action defaulted to download from the Astral Mirror\nand use GitHub as a fallback for both the version manifest and the uv\narchives. This change introduced a bug where\n<code>download-from-astral-mirror: false</code> was adhered to for the\nuv archives but ignored for the version manifest.</p>\n<p>Thank you <a\nhref=\"https://github.com/Rudra-G-23\"><code>@​Rudra-G-23</code></a> for\ncontributing to this fix.</p>\n<h2>🐛 Bug fixes</h2>\n<ul>\n<li>Respect the mirror setting when selecting the version manifest <a\nhref=\"https://github.com/eifinger\"><code>@​eifinger</code></a> and <a\nhref=\"https://github.com/Rudra-G-23\"><code>@​Rudra-G-23</code></a> (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1164\">#1164</a>)</li>\n</ul>\n<h2>🧰 Maintenance</h2>\n<ul>\n<li>chore: update known checksums for 0.13.12 @<a\nhref=\"https://github.com/apps/github-actions\">github-actions[bot]</a>\n(<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1163\">#1163</a>)</li>\n</ul>\n<h2>📚 Documentation</h2>\n<ul>\n<li>docs: update version references to v10.4.1 @<a\nhref=\"https://github.com/apps/github-actions\">github-actions[bot]</a>\n(<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1159\">#1159</a>)</li>\n</ul>\n</blockquote>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/36300bab3f61b84e19f32b6bd26b7897f3c7e951\"><code>36300ba</code></a>\nRespect the mirror setting when selecting the version manifest (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1164\">#1164</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/521745f16c7559289831eec88bac40ed07bdfe1f\"><code>521745f</code></a>\nchore: update known checksums for 0.13.12 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1163\">#1163</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/7858f7849111727f0efd6f52693b726033132b8c\"><code>7858f78</code></a>\ndocs: update version references to v10.4.1 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1159\">#1159</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/2a39bcff78b189a5800d31cfcf0205c7a3e8381e\"><code>2a39bcf</code></a>\nchore: update known checksums for 0.13.11 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1158\">#1158</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/8d293aae84cfe34ff8371dcea170a3c80e239e35\"><code>8d293aa</code></a>\nchore: update known checksums for 0.13.10 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1157\">#1157</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/d94473f053da0756d20a920a482175228133e478\"><code>d94473f</code></a>\nchore(deps): bump zizmorcore/zizmor-action from 0.7.1 to 0.8.0 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1154\">#1154</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/36240b6817f1c20ccac0da7d9df9dd8a5ab8dfb5\"><code>36240b6</code></a>\nShow the version in release workflow run names (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1151\">#1151</a>)</li>\n<li><a\nhref=\"https://github.com/astral-sh/setup-uv/commit/18988916a6ca794fd3addec862875be864a940ea\"><code>1898891</code></a>\ndocs: update version references to v10.4.0 (<a\nhref=\"https://redirect.github.com/astral-sh/setup-uv/issues/1150\">#1150</a>)</li>\n<li>See full diff in <a\nhref=\"https://github.com/astral-sh/setup-uv/compare/1db35dd8eee11c5894872e0b383ae6c406cf738d...36300bab3f61b84e19f32b6bd26b7897f3c7e951\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=astral-sh/setup-uv&package-manager=github_actions&previous-version=10.4.0&new-version=10.4.2)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-30T14:30:14Z",
          "tree_id": "b6ce72c105459fcdf2cc06e62b3332f81b26c5b3",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/0249112a472d03866549c618360a5a4a35c0da88"
        },
        "date": 1798650403034,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 1749.329296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 1703.9734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 1375.76708984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 8.9244140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 45.49619140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 8.7142578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 44.9888671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 2.29384765625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 11.5275390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 2.1890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 11.43037109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 1055.83896484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 244.59248046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 1091.59794921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 240.23486328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 665.56845703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 60.52255859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 650.15654296875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 585.669921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 61.44716796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1406.16513671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 957.285546875,
            "unit": "MiB/s"
          }
        ]
      }
    ]
  }
}