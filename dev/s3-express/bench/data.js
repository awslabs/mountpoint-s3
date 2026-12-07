window.BENCHMARK_DATA = {
  "lastUpdate": 1796678965929,
  "repoUrl": "https://github.com/awslabs/mountpoint-s3",
  "entries": {
    "Throughput Benchmark (S3 Express One Zone)": [
      {
        "commit": {
          "author": {
            "email": "prikaru@amazon.com",
            "name": "Priyankakarumuru1",
            "username": "Priyankakarumuru1"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "61a93af6715d16f474a5684ba7ab5dc61e4a5b8c",
          "message": "Remove remaining Amazon Linux 2 references (#2033)\n\nAmazon Linux 2 reached end of support on June 30, 2026. This adds a\nchangelog entry announcing that AL2 is no longer tested and recommending\nAmazon Linux 2023, and enables FUSE 3 tests on the AL2023 arm CI runner.\n\n- Add a changelog entry under breaking changes recommending Amazon Linux\n2023.\n- Remove the FUSE 3 exclusion for the AL2023 arm runner in\n`integration.yml`. It was added when that runner was Amazon Linux 2,\nwhich has no fuse3. The runner is now AL2023, which does.\n\nThe PyTorch example update will follow in a separate PR.\n\n### Does this change impact existing behavior?\n\nNo change to Mountpoint itself. The changelog entry is listed under\nbreaking changes because AL2 is no longer tested or supported, although\nreleases may continue to install and run on it. CI now also runs the\nFUSE 3 tests on the AL2023 arm runner.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nYes, a changelog entry announcing that Amazon Linux 2 is no longer\ntested. No version change.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Priyankakarumuru1 <prikaru@amazon.com>",
          "timestamp": "2026-11-11T22:07:58Z",
          "tree_id": "e9aee27d4884a74475f980c5aabac7a50c974723",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/61a93af6715d16f474a5684ba7ab5dc61e4a5b8c"
        },
        "date": 1794451880987,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5078.531640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4463.07099609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5833.69755859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 103.82255859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 150.12861328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 100.95146484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 138.108984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 25.692578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 36.99443359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 24.478515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 34.07109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6272.726171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 541.73779296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5359.215625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 532.49228515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 2099.462890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 136.33671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1550.1119140625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1535.89482421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 133.5974609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1708.8189453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1144.6931640625,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "prikaru@amazon.com",
            "name": "Priyankakarumuru1",
            "username": "Priyankakarumuru1"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "12f00c23775ed78a6a687cf34c39fd118dba95d8",
          "message": "Fix mount timeout when cleaning up a large cache (#2024)\n\nWhen Mountpoint runs in the background, the child process removes any\ncache directory left over from a previous run before mounting, while the\nparent waits at most 30 seconds for the mount status. Removing a large\nleftover cache can take longer, so the mount fails with `Timeout after\n30 seconds while waiting for mount process to be ready`. Fixes #1251.\n\n* The child still removes the directory synchronously, as today.\n* While it does, a separate thread in the child sends a heartbeat byte\nto the parent every second. Heartbeats stop as soon as the cleanup ends,\nso the rest of the mount keeps the 30 second timeout.\n* The parent waits with `poll` instead of a separate thread and channel.\nEach heartbeat restarts the 30 second timeout, and signals interrupting\n`poll` don't extend it. The parent prints a warning if the cleanup takes\nlonger than 30 seconds.\n* If the parent can't read the child's status, it stops the child\ninstead of waiting for it to exit.\n* The child closes the read end of the pipe right after the fork.\n\nThe new code is in `mountpoint-s3/src/mount_progress.rs`.\n\n### Testing\n\n* Unit tests for the status and heartbeat messages, the timeout once\nheartbeats stop, the child exiting without a status, and errors reading\nthe status.\n* Added `run_in_background_large_cache_cleanup_does_not_time_out` to\n`fork_test.rs`. It creates 2M files, so it's `#[ignore]` and needs to be\nrun manually.\n* Manually mounted in the background with a 400,000-file leftover cache:\nthe mount succeeded after 78 seconds, printed the warning at 30 seconds,\nand emptied the cache.\n\n### Does this change impact existing behavior?\n\nYes. With a large leftover cache, the mount now waits for the cleanup to\nfinish instead of failing after 30 seconds. There's no timeout while the\nold cache is removed, but the rest of the mount still fails if it makes\nno progress for 30 seconds. That error now reads `Timeout while waiting\nfor mount process to be ready: no progress for 30 seconds`. Other mounts\nare unaffected.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nYes, changelog entry added for `mountpoint-s3`. No version change\nneeded, it's already at an unreleased v1.25.0.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Priyankakarumuru1 <prikaru@amazon.com>",
          "timestamp": "2026-11-12T02:07:22Z",
          "tree_id": "82a3c26348674b30cdd30abb3dcd3ebd5dd22ba4",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/12f00c23775ed78a6a687cf34c39fd118dba95d8"
        },
        "date": 1794459866784,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5144.53154296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4632.00283203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5979.35107421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 100.92490234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 148.9322265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 98.13740234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 136.289453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 24.45439453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 37.26201171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 23.41025390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 33.534765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6499.95732421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 531.67060546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5349.0078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 528.49306640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1481.35517578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 136.326953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1493.47314453125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1481.08837890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 132.12783203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1984.384765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1185.11474609375,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "prikaru@amazon.com",
            "name": "Priyankakarumuru1",
            "username": "Priyankakarumuru1"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "51c4d18fad9b1af0945852a24a023de5886fcb70",
          "message": "Move release package validation from Amazon Linux 2 to AL2023 (#2036)\n\nAmazon Linux 2 reached end of support on June 30, 2026. This moves the\nrelease validation scripts for the rpm and tar.gz artifacts from Amazon\nLinux 2 to Amazon Linux 2023.\n\n- `validate.py`: replace the `al2` OS option with `al2023`, using the\n`amazonlinux:2023` image.\n- Rename `validate-{rpm,gzip}-al2.sh` to `-al2023.sh` and switch `yum`\nto `dnf`.\n- Install the full `gnupg2` with `--allowerasing`. The AL2023 image\nships `gnupg2-minimal`, which conflicts with `gnupg2` and has no\n`gpg-agent`, so `gpg --import` fails without it.\n- Drop the `yum update -y` step. `dnf install` refreshes repository\nmetadata itself, and skipping a full system update keeps validation\nfaster and more reproducible.\n\nTested locally on x86_64 following the release runbook (1.3.4), against\n1.24.0 and the `giab` bucket:\n- `--artifact rpm --os al2023`: signature verified, `mount-s3 1.24.0`\ninstalled, bucket mounted and listed.\n- `--artifact gzip --os al2023`: signature verified, `mount-s3 1.24.0`\ninstalled, bucket mounted and listed.\n\narm64 not tested locally.\n\n### Does this change impact existing behavior?\n\nOnly the manual release validation tooling. The `--os al2` option\nbecomes `--os al2023`, and the release runbook will be updated to match\nafter this merges.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. This is internal release tooling and doesn't affect Mountpoint or\nany crate. No version change.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Priyankakarumuru1 <prikaru@amazon.com>",
          "timestamp": "2026-11-12T11:43:26Z",
          "tree_id": "96abe1e472398e6cebc6103b51aed9b1660790ce",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/51c4d18fad9b1af0945852a24a023de5886fcb70"
        },
        "date": 1794492327821,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5053.1986328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4515.85439453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5994.58076171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 103.32353515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 147.283984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 99.50693359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 137.481640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 25.0212890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 37.2201171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 23.92763671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 33.81982421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6405.217578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 537.854296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5307.81572265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 527.8408203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1917.3005859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 128.979296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1491.85302734375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1299.2037109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 129.35439453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1724.60673828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 961.6833984375,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "jetong@amazon.co.uk",
            "name": "Jensen Tong",
            "username": "jet-tong"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "c18f30d82f76457f3e8ff882a4d29451654aeb24",
          "message": "Update changelogs to prepare v1.25.0 release (#2035)\n\n### Description\n\n- Add v1.25.0 / v0.x.0 changelog headers\n- Add missing mountpoint-s3 entries: #1954 (directory lookup after empty\nlist pages, which I think affects customer behaviour in mount-s3 usage)\nand the CRT update #1967, #2010, #2020 (with some important mount-s3\nfacing changes)\n- Add missing #2032 PR links\n- Credit external contributors on #1957, #1985, #1954 and #2023 (just\nbecause previous releases did that)\n\n### Does this change impact existing behavior?\n\nNo\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nThis PR changes changelog entries and does not need a change log entry.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Jensen Tong <jetong@amazon.com>\nCo-authored-by: Jensen Tong <jetong@amazon.com>",
          "timestamp": "2026-11-12T14:22:53Z",
          "tree_id": "0bee418b6bee203ddd057bb02d6e9cfb74293019",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/c18f30d82f76457f3e8ff882a4d29451654aeb24"
        },
        "date": 1794502020670,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5143.724609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4594.69052734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5876.235058593749,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 103.98564453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 150.1744140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 101.78046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 138.01845703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 25.44482421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 36.59970703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 24.01953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 34.88095703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6533.0048828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 541.07197265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5286.6365234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 537.01318359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1922.950390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 135.08046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1526.5384765625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1345.15029296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 132.28359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1849.878125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1151.81689453125,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "prikaru@amazon.com",
            "name": "Priyankakarumuru1",
            "username": "Priyankakarumuru1"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "2b391202bb2ac04812e5c606d7c8ee61e0cb21a9",
          "message": "Update PyTorch example for Amazon Linux 2023 (#2037)\n\nAmazon Linux 2 is no longer supported, so this updates the PyTorch\nexample to use Amazon Linux 2023.\n\n- Use the Amazon Linux 2023 PyTorch Deep Learning AMI.\n- Pin PyTorch library versions that still work with the example.\n- Install the example's dependencies in a separate virtual environment,\nso the AMI's own PyTorch isn't changed.\n- Install Mountpoint with `dnf`.\n- Note that the existing results came from an older setup.\n\nTesting: ran the full example on a GPU instance with the Amazon Linux\n2023 PyTorch Deep Learning AMI. Training completed successfully.\n\n### Does this change impact existing behavior?\n\nNo. This only changes the example's README and requirements.txt.\nMountpoint itself is unchanged.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. It's a documentation change to an example and doesn't affect any\ncrate.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Priyankakarumuru1 <prikaru@amazon.com>",
          "timestamp": "2026-11-12T16:44:49Z",
          "tree_id": "3d2b4e79198d65c61037b7fc39a49e4886a8e2d2",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/2b391202bb2ac04812e5c606d7c8ee61e0cb21a9"
        },
        "date": 1794513319875,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5115.1380859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4482.11044921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5808.340625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 102.90126953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 147.5498046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 100.09013671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 137.366015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 25.74658203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 36.58720703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 24.1744140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 34.11767578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6394.43896484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 540.72666015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5272.183984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 533.850390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 2022.1021484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 130.728125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1716.29892578125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1342.85283203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 129.59228515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1450.47431640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 943.54775390625,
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
          "id": "8bde58ccb2ff596e342b24baa732bb2b3ad9d261",
          "message": "Make the FUSE test client and test sessions async (#2038)\n\nThe FUSE tests in `mountpoint-s3-fs` seed and inspect the bucket through\nthe `TestClient` trait, and create their mounts through\n`TestSessionCreator`. Both were synchronous: the implementations wrapped\nevery async call to `MockClient` and every call to the AWS SDK client in\n`tokio_block_on`, which builds and drops a new Tokio runtime for each\ncall, and the S3 sessions built their SDK client the same way. This\nchange makes the helpers async, so that tests await them on their own\nruntime. It prepares the test harness for clients that have to run on\nthe test's runtime, and removes the throwaway runtimes.\n\n- `TestClient` is an `#[async_trait]` trait, and its implementations\nawait their clients directly.\n- `TestSessionCreator` is an alias of `AsyncFnOnce(&str,\nTestSessionConfig) -> TestSession`. `mock_session::new`,\n`s3_session::new` and the creators that `new_with_cache` returns are\nasync. `s3_session::new_with_test_client` and\n`new_with_test_client_and_disk_cache` take an SDK client that the caller\nhas built, and stay synchronous.\n- The FUSE tests, the direct I/O test and the stress scenarios are\n`#[tokio::test]` functions. The test bodies that take a session creator\nare async functions, and the `test_case` and `test_matrix` attributes\nare unchanged. The tests still exercise the mount with blocking file\nsystem calls, which is fine on the test's current-thread runtime: the\nmount is served by the FUSE worker threads and the file system's own\nruntime, and the tests only use their runtime when they await the test\nclient.\n- The shared `tokio_block_on` helper in `tests/common` is removed,\ntogether with `create_objects`, an S3 helper that no test uses.\n\nA few tests needed more than an added `.await`:\n\n- `multi_thread_test` writes to and closes the file on another thread as\nbefore, and checks the bucket on the test's thread after joining it.\n- The metrics tests run in a forked child process with\n`rusty_fork_test!`, which only supports synchronous test functions, so\neach of them runs its body on a current-thread runtime of its own.\n- The FUSE reference tests run as synchronous proptest bodies, so the\nMountpoint side of the comparison owns a current-thread runtime to\ncreate its session and to seed the bucket.\n- The test matrix of `open_after_closing_empty_file_test` names the\nsession creators `MOCK` and `S3` with `use` aliases, because the type of\nan async function cannot be written as the function pointer type that\nthe constants had. The test names are unchanged.\n\n### Does this change impact existing behavior?\n\nNo. The change only touches test code. The same tests run with the same\nnames and assertions.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. The change only touches test code and doesn't affect any published\ncrate.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-11-13T13:38:18Z",
          "tree_id": "af7f0846ed5f56c19b5aebca5b33aa52483720cb",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/8bde58ccb2ff596e342b24baa732bb2b3ad9d261"
        },
        "date": 1794585530889,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5117.351953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4476.68369140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5905.5908203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 113.13935546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 151.05322265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 110.11376953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 141.46376953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 27.88017578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 36.76796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 25.5609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 35.25517578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6267.33740234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 543.2447265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5302.54267578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 536.85771484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1811.05166015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 133.843359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1532.55595703125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1233.50009765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 130.89365234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1688.86123046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 946.53232421875,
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
          "id": "40952b3f45dcec9bbfdb0f3460f364e8002abf93",
          "message": "Add a CI check for the release binary's shared-library requirements (#2040)\n\nAdd a CI check to the release binary to verify:\n- We do not accidentally gain extra needed libraries\n- The minimum symbol version required by our needed libraries does not\nincrease by accident.\n\nIt is fine for us to drop shared libraries, and also to use a lower\nversion and have the check pass.\n\nAdding this as a prerequisite to a change to our official build system\nto help us verify no runtime dependencies have changed.\n\nYou can recreate the baseline with a Mountpoint binary using\n`--emit-baseline`\n\n### Does this change impact existing behavior?\n\nNo\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Simon Beal <simobeal@amazon.com>",
          "timestamp": "2026-11-13T15:02:34Z",
          "tree_id": "8b18ffe08ca35d1dfd67e8bba7190a8c9520de77",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/40952b3f45dcec9bbfdb0f3460f364e8002abf93"
        },
        "date": 1794600116853,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5233.39609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4637.5541015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5890.405371093751,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 103.994140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 149.2494140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 101.765625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 138.1013671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 26.61689453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.20927734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 24.08896484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 35.78759765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6540.1541015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 547.41162109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5344.5078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 536.1849609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1989.62900390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 130.00185546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1826.13125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1468.47353515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 133.25908203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1403.64755859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 930.053125,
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
          "id": "4617ada25cba10c4aaa0185ff35e669f7c965a5a",
          "message": "Bump taiki-e/install-action from 2.89.1 to 2.90.3 (#2044)\n\nBumps\n[taiki-e/install-action](https://github.com/taiki-e/install-action) from\n2.89.1 to 2.90.3.\n<details>\n<summary>Release notes</summary>\n<p><em>Sourced from <a\nhref=\"https://github.com/taiki-e/install-action/releases\">taiki-e/install-action's\nreleases</a>.</em></p>\n<blockquote>\n<h2>2.90.3</h2>\n<ul>\n<li>\n<p>Update <code>yq@latest</code> to 4.54.2.</p>\n</li>\n<li>\n<p>Update <code>vacuum@latest</code> to 0.39.3.</p>\n</li>\n<li>\n<p>Update <code>syft@latest</code> to 1.57.0.</p>\n</li>\n<li>\n<p>Update <code>rclone@latest</code> to 1.76.0.</p>\n</li>\n<li>\n<p>Update <code>protoc-gen-connect-openapi@latest</code> to 0.30.0.</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.11.3.</p>\n</li>\n<li>\n<p>Update <code>kingfisher@latest</code> to 2.17.0.</p>\n</li>\n<li>\n<p>Update <code>biome@latest</code> to 2.6.6.</p>\n</li>\n</ul>\n<h2>2.90.2</h2>\n<ul>\n<li>\n<p>Update <code>trivy@latest</code> to 0.76.2.</p>\n</li>\n<li>\n<p>Update <code>tombi@latest</code> to 1.10.0.</p>\n</li>\n<li>\n<p>Update <code>prek@latest</code> to 0.5.10.</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.11.2.</p>\n</li>\n<li>\n<p>Update <code>mdbook-d2@latest</code> to 0.3.10.</p>\n</li>\n<li>\n<p>Update <code>cargo-zigbuild@latest</code> to 0.24.1.</p>\n</li>\n<li>\n<p>Update <code>cargo-tarpaulin@latest</code> to 0.37.6.</p>\n</li>\n<li>\n<p>Update <code>biome@latest</code> to 2.6.5.</p>\n</li>\n</ul>\n<h2>2.90.1</h2>\n<ul>\n<li>\n<p>Update <code>zizmor@latest</code> to 1.32.0.</p>\n</li>\n<li>\n<p>Update <code>uv@latest</code> to 0.13.7.</p>\n</li>\n<li>\n<p>Update <code>typos@latest</code> to 1.52.0.</p>\n</li>\n<li>\n<p>Update <code>tombi@latest</code> to 1.9.9.</p>\n</li>\n<li>\n<p>Update <code>syft@latest</code> to 1.56.0.</p>\n</li>\n<li>\n<p>Update <code>mise@latest</code> to 2026.11.0.</p>\n</li>\n<li>\n<p>Update <code>kache@latest</code> to 2.0.0.</p>\n</li>\n<li>\n<p>Update <code>cargo-nextest@latest</code> to 0.9.151.</p>\n</li>\n</ul>\n<!-- raw HTML omitted -->\n</blockquote>\n<p>... (truncated)</p>\n</details>\n<details>\n<summary>Commits</summary>\n<ul>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/cfdb7ed4ccc7c7dce37759eae89dc5674b469b39\"><code>cfdb7ed</code></a>\nRelease 2.90.3</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/0a7121930a2b50a86493394ff371be5944d87f42\"><code>0a71219</code></a>\nUpdate <code>yq@latest</code> to 4.54.2</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/4072c983d74b307847287f7220fce7a9c141b992\"><code>4072c98</code></a>\nUpdate <code>vacuum@latest</code> to 0.39.3</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/d429e9b8ea70b66f46e73feb606ddc9ee0f4efde\"><code>d429e9b</code></a>\nUpdate <code>syft@latest</code> to 1.57.0</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/24c26286aac008b9637a57b31fe0b3ddb2bd4ded\"><code>24c2628</code></a>\nUpdate <code>rclone@latest</code> to 1.76.0</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/ab9bbc83facfaf93b4b8c40d6b13ddc1bb0169a3\"><code>ab9bbc8</code></a>\nUpdate <code>protoc-gen-connect-openapi@latest</code> to 0.30.0</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/4bff33fa4dd584dfccaa7582398a2b31ddd8f0cb\"><code>4bff33f</code></a>\nUpdate <code>mise@latest</code> to 2026.11.3</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/cdf8dc3a14f3d788d3da291c51381dd2849ae5cf\"><code>cdf8dc3</code></a>\nUpdate <code>kingfisher@latest</code> to 2.17.0</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/b8b14a4959fcb616bab58d718dcffcc06ecc6bdb\"><code>b8b14a4</code></a>\nUpdate <code>biome@latest</code> to 2.6.6</li>\n<li><a\nhref=\"https://github.com/taiki-e/install-action/commit/3a3daafd3b7f23b8f65d9f5ba2db203fb59b79e2\"><code>3a3daaf</code></a>\nRelease 2.90.2</li>\n<li>Additional commits viewable in <a\nhref=\"https://github.com/taiki-e/install-action/compare/v2.89.1...v2.90.3\">compare\nview</a></li>\n</ul>\n</details>\n<br />\n\n\n[![Dependabot compatibility\nscore](https://dependabot-badges.githubapp.com/badges/compatibility_score?dependency-name=taiki-e/install-action&package-manager=github_actions&previous-version=2.89.1&new-version=2.90.3)](https://docs.github.com/en/github/managing-security-vulnerabilities/about-dependabot-security-updates#about-compatibility-scores)\n\nDependabot will resolve any conflicts with this PR as long as you don't\nalter it yourself. You can also trigger a rebase manually by commenting\n`@dependabot rebase`.\n\n[//]: # (dependabot-automerge-start)\n[//]: # (dependabot-automerge-end)\n\n---\n\n<details>\n<summary>Dependabot commands and options</summary>\n<br />\n\nYou can trigger Dependabot actions by commenting on this PR:\n- `@dependabot rebase` will rebase this PR\n- `@dependabot recreate` will recreate this PR, overwriting any edits\nthat have been made to it\n- `@dependabot show <dependency name> ignore conditions` will show all\nof the ignore conditions of the specified dependency\n- `@dependabot ignore this major version` will close this PR and stop\nDependabot creating any more for this major version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this minor version` will close this PR and stop\nDependabot creating any more for this minor version (unless you reopen\nthe PR or upgrade to it yourself)\n- `@dependabot ignore this dependency` will close this PR and stop\nDependabot creating any more for this dependency (unless you reopen the\nPR or upgrade to it yourself)\n\n\n</details>\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-16T11:01:53Z",
          "tree_id": "fe59401dcbed86ace10f08c18d8cc0bede47e8bd",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/4617ada25cba10c4aaa0185ff35e669f7c965a5a"
        },
        "date": 1794835362621,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5084.10517578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4531.93076171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5940.72998046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 112.23408203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 159.17177734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 108.409375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 145.1005859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 26.94462890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.34521484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 25.51484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.08056640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6316.17421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 546.3115234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5270.06669921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 540.61953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1576.0169921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 138.77763671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1630.07177734375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1256.6232421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 131.25693359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1343.37265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 913.7115234375,
            "unit": "MiB/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "jetong@amazon.co.uk",
            "name": "Jensen Tong",
            "username": "jet-tong"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "0d76acf34fc7f7fe86f76b70058ef1b8307c62fa",
          "message": "Update publishing crates doc as fuser is in a different workspace (#2042)\n\n### Description\n\nUpdate `doc/PUBLISHING_CRATES.md` for the crate layout after #2005.\n\nSince #2005, `mountpoint-s3-fuser` declares its own `[workspace]` and is\nexcluded from the root workspace. So `cargo publish --workspace` does\nnot include it, `-p mountpoint-s3-fuser` cannot select it, and `cargo\npublish --workspace --dry-run` fails at `mountpoint-s3-fs` until the new\nfuser version is on crates.io.\n\n- Publish `mountpoint-s3-fuser` first with `--manifest-path\nmountpoint-s3-fuser/Cargo.toml`.\n- Move the workspace dry run after it.\n- Keep the per-crate steps for the other crates, and add publishing all\nfour together with `cargo publish --workspace` when they all need a\nrelease (it is the process used for the v1.25.0 release, a slightly\nquicker way to publish them all together :) )\n\n### Does this change impact existing behavior?\n\nNo.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Jensen Tong <jetong@amazon.com>\nCo-authored-by: Jensen Tong <jetong@amazon.com>",
          "timestamp": "2026-11-16T11:41:06Z",
          "tree_id": "3556337ce06bdb7f7248bbd65a45fc3804b3cb96",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/0d76acf34fc7f7fe86f76b70058ef1b8307c62fa"
        },
        "date": 1794837847133,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5093.19384765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4571.1228515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5944.4478515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 116.67490234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 156.35185546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 114.2212890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 142.929296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 29.01689453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.237890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 27.4537109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 35.16884765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6579.388671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 545.3453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5381.46591796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 537.6658203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1583.6966796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 129.87216796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1814.95166015625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1382.2943359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 130.759765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1842.2931640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1024.5482421875,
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
          "id": "a51612942fb0e301ee50177f85289772d47c30a3",
          "message": "Update dependencies and replace humantime-serde with jiff (#2046)\n\n`cargo deny` fails on two new advisories:\n\n* RUSTSEC-2026-0544 (heap buffer overflow in zlib) affects `libz-sys`\n1.1.31, a build dependency through `built` and `git2`. Running `cargo\nupdate` moves it to 1.1.33, along with routine updates to other\ndependencies.\n* RUSTSEC-2026-0542 marks `humantime` as unmaintained, with no fixed\nversion. It was only used, through `humantime-serde`, to parse the\ndurations in the `s3io_benchmark` example configuration. The example now\nuses `jiff`, which parses the same duration strings (such as `100ms` or\n`1h 30m`) and ISO 8601 durations, but rejects days and weeks.\n\nRemove the ignore entry for RUSTSEC-2025-0141 from `deny.toml`, as\n`bincode` is no longer a dependency.\n\n### Does this change impact existing behavior?\n\nNo. Mountpoint is unchanged. The `s3io_benchmark` example no longer\naccepts durations in days or weeks.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo. Only `Cargo.lock`, a dev-dependency and an example change.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-11-17T14:07:54Z",
          "tree_id": "fb2e1bec726a6cb00160171d83d121b3bf6bc394",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/a51612942fb0e301ee50177f85289772d47c30a3"
        },
        "date": 1794933200940,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5133.02509765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4516.70234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5949.378515625001,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 109.34931640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 156.023046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 105.69365234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 142.08623046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 25.9935546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 37.9248046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 26.3251953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.3681640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6309.8919921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 541.1060546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5304.751953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 537.37822265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1541.2048828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 137.9845703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1496.18115234375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1320.93056640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 129.48076171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1410.95078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1046.75703125,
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
          "id": "1cae0a438b6d7b4fed1df06965aed2fca5cc99b3",
          "message": "Keep the disk data cache within its limit while blocks are being written (#2041)\n\n`DiskDataCache::put_block` evicted blocks until the cache was within its\nlimit, and then wrote the new block. The check counted neither the new\nblock nor the blocks that other puts were still writing. A single put\ncould therefore leave the cache one block over its limit, and concurrent\nputs that all saw the same free space could overshoot it by one block\neach. With the default limit, which keeps 5% of the file system free,\nthe file system could end up with less free space than that.\n\nA put now computes the size of its block on disk and reserves room for\nit. It then evicts until the limit holds with all the room reserved by\nputs in progress, taking the usage lock for each eviction as before. It\nreleases the room once the block is in the usage index, or when the\nwrite fails. With `--max-cache-size`, a block that cannot fit even in an\nempty cache fails without evicting anything.\n\n### Does this change impact existing behavior?\n\nYes, as a bug fix. The local cache stays within `--max-cache-size`, or\nwithin the default free-space limit, while blocks are being written, so\nit can hold one block fewer than before for the same limit. A\n`--max-cache-size` smaller than one cache block caches nothing; it used\nto keep one block. A block is also not cached when the blocks that are\nbeing written already fill the `--max-cache-size`. No CLI flags or\ndefaults change.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nYes. There are changelog entries for `mountpoint-s3-fs` and\n`mountpoint-s3`, with patch bumps for the fix: `mountpoint-s3-fs` 0.12.0\nto 0.12.1 and `mountpoint-s3` 1.25.0 to 1.25.1.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-11-17T21:00:21Z",
          "tree_id": "e141f37c09d93048c106a386e481f2fda242cc55",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/1cae0a438b6d7b4fed1df06965aed2fca5cc99b3"
        },
        "date": 1794957942285,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5168.224804687499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4377.82314453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5839.774609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 108.19833984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 154.13330078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 105.4251953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 142.08173828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 27.24853515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.1908203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 25.39560546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 35.42890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6491.55439453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 538.1435546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5359.84736328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 532.15234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1940.997265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 128.5400390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1572.70283203125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1321.73447265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 131.2140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1711.4791015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1102.4880859375,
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
          "id": "60d95c713843c2a75771adb6f743958d7930de90",
          "message": "Upgrade cargo-about to 0.9.2 for the third-party attribution (#2047)\n\nRelease packages ship a `THIRD_PARTY_LICENSES` file generated by\ncargo-about. This change upgrades cargo-about from 0.8.2 to 0.9.2 in\n`package/Dockerfile` and in the SRPM CI job: 0.8.2 can silently leave\nout linked crates that are reached through optional dependencies, while\n0.9.2 lists every crate that `cargo tree -e normal` reports for\n`mountpoint-s3` on x86_64 and aarch64 Linux. The generated attribution\nkeeps every current entry and only adds `md-5` (an optional dependency\nof `mountpoint-s3-client`'s `mock` feature) and a few licence texts that\n0.8.2 left out.\n\nThe change also removes the `no-clearly-defined` option from\n`package/attribution.toml`: cargo-about 0.9 rejects it, and it has had\nno effect since ClearlyDefined support was removed in 0.8.0. cargo-about\n0.8.2 produces the same attribution without it.\n\n`cargo deny` passes without changes to `deny.toml`.\n\n### Does this change impact existing behavior?\n\nNo change to Mountpoint's behaviour. The shipped attribution includes a\nfew more licence texts.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nNo: packaging tooling only.\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\nSigned-off-by: Alessandro Passaro <alexpax@amazon.com>\nCo-authored-by: Alessandro Passaro <alexpax@amazon.com>",
          "timestamp": "2026-11-18T08:33:37Z",
          "tree_id": "bd828a3beb81959e1d1aa7f047ad64165f951170",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/60d95c713843c2a75771adb6f743958d7930de90"
        },
        "date": 1794999555000,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5107.9333984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4497.7078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5891.052929687499,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 108.55390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 156.2525390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 107.1814453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 143.523046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 27.52744140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.3703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 25.780078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.13486328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6226.4939453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 545.3537109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5329.1310546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 538.54921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1669.87314453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 137.804296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1459.130859375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1428.584765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 130.65419921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1804.4361328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 977.26669921875,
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
          "id": "d1045f2aa9bef19903219296b71775ac3ebd568a",
          "message": "Update CRT submodules to latest releases and pin the default credentials chain (#2049)\n\nUpdate the CRT submodules to the latest releases:\n\n* `aws-c-auth` `v1.0.3` -> `v1.1.0`\n* `aws-c-http` `v1.1.1` -> `v1.3.0`\n* `aws-c-io` `v1.1.1` -> `v1.1.2`\n* `aws-lc` `v5.12.0` -> `v5.15.0`\n* `s2n-tls` `v1.7.13` -> `v1.7.14`\n\nAll other submodules are already at their latest release.\n\nThe new `aws-c-auth` adds an option to pin the default credentials\nprovider chain to the first provider that returns credentials\n(awslabs/aws-c-auth#317). This PR exposes it in `mountpoint-s3-crt` as\n`CredentialsProviderChainDefaultOptions::pin_credential_provider`, and\n`S3CrtClient` always sets it for `S3ClientAuthConfig::Default`.\n\n### Does this change impact existing behavior?\n\nNo breaking changes for Mountpoint users. Changes in behavior:\n- Mountpoint no longer switches to a different AWS credentials source\nwhen the one it is using fails to refresh credentials. Requests that\nneed new credentials fail until that source recovers.\n\nThe compressed `mountpoint-s3-crt-sys` crate is 9.55MiB, within the\n10MiB crates.io limit.\n\n### Does this change need a changelog entry? Does it require a version\nchange?\n\nYes. \n\n<details>\n  <summary>Full CRT changelog:</summary>\n\n```\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-auth 6f9496f2f..cf69fb7ed:\n  > chore(release): minor-update to VERSION - 1.1.0\n  > Fix a crash triggered by failure to fully construct an IMDS client (#316)\n  > Add optional sticky provider chain (#317)\n  > Actually use the tls context in the imds client if appropriate (#313)\n  > chore(release): patch-update to VERSION - 1.0.4\n  > Preserve and use the sign-in region in the login token (#308)\n  > updating macos runner (#310)\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-http d19eabf4c..f97e6cfeb:\n  > chore(release): minor-update to VERSION - 1.3.0\n  > feat: stream acquision timeout (#597)\n  > HTTP/2 stream manager updates (#596)\n  > chore(release): minor-update to VERSION - 1.2.0\n  > Stream manager config (#595)\n  > Reject duplicate Content-Length header in h1_encoder (#571)\nSubmodule mountpoint-s3-crt-sys/crt/aws-c-io cbc368573..eac372568:\n  > chore(release): patch-update to VERSION - 1.1.2\n  > Add a static default event loop group with a loop cap (#861)\n  > updating macos runner (#859)\n  > [s2n_tls] Fix const ALPN buffers (#856)\n  > Fix epoll event loop delays tasks after device suspend  (#840)\nSubmodule mountpoint-s3-crt-sys/crt/aws-lc cd481c207..4378134b6:\n  > Prepare v5.15.0 (#3805)\n  > ci: bump xwin to 0.10.0 to fix cross-clang-cl-ninja toolchain setup (#3789)\n  > Add OPENSSL_cpuid_setup for aarch64 QNX (#3780)\n  > delocate: handle .set aliases inside relro sections (#3681)\n  > Test that RSA_X931_PADDING is rejected (#3778)\n  > fix(evp): Preserve zero-length update behavior (#3771)\n  > Bump AWSLC_API_VERSION to 38 (#3786)\n  > test(tool-openssl): Verify x509 serial persistence (#3745)\n  > Rename SHAKE128_Init_x4, expose batched SHAKE256 and add into MLDSA (#2917)\n  > Enforce CN name constraints for boundary hyphens and trailing dots (#3708)\n  > Mark FIPS 1.x branches as no longer actively maintained (#3776)\n  > Use macos-latest for aws-lc-rs iOS CI (#3774)\n  > Reject ChaCha20-Poly1305 counter wrap in EVP_CIPHER (#3722)\n  > fix(tool-openssl): Accept trusted CA certificates (#3760)\n  > Gate Neoverse x4 Keccak dispatch on runtime SHA3 support (#3720)\n  >  Isolate fork-PR fuzz storage from trusted builds (#3580)\n  > Reject a zero modulus in RSA_verify_PKCS1_PSS_mgf1 (#3706)\n  > CI: move image promotion to a dedicated role and remove image writes from the shared runner role (#3573)\n  > Add overflow checks to a2i/PEM/name/TXT_DB parsers (#3673)\n  > Exclude generated obj_dat.h from clang-tidy review (#3757)\n  > Prepare v5.14.0 (#3758)\n  > Separate VM setup from the tests in BSD CI so infra flakes do not alarm (#3752)\n  > Match OpenSSL s_client cipher parsing (#3756)\n  > ci: drop SM4 hunk from tpm2-tss integration patch (#3755)\n  > Fix libwebsockets v5.1.0 integration tests (#3750)\n  > Make SSL_set_SSL_CTX apply the new context's cipher suites and verify sigalgs (#3633)\n  > Fix flaky pkeyutl decryption failure test (#3748)\n  > Freeze mainline ABI against AWS-LC-FIPS 5 until 6.0.0 (#3667)\n  > Restrict permissions on secret files written by the CLI tools (#3577)\n  > cmake: set Win7 target for old mingw-w64 gcc only (#3660)\n  > Fix Ubuntu 26.04 integration test failures (#3747)\n  > Cleanse ML-DSA SHAKE contexts on release (#3737)\n  > fix(console): pass correct buffer size to WideCharToMultiByte (#3641)\n  > Prepare v5.13.0 (#3749)\n  > Pin RFC 6125 CN-fallback behavior for duplicate SANs (#3668)\n  > Harden ACVP large-data hash handling (#3628)\n  > Validate Ed25519 inputs in ACVP modulewrapper (#3626)\n  > Add raw ChaCha20 EVP_CIPHER (EVP_chacha20) (#3704)\n  > Reject repeated AES-CCM encryption updates (#3721)\n  > Retry BSD CI package installs to tolerate transient mirror errors (#3736)\n  > feat(tool-openssl): Add digest selection to x509 signing (#3710)\n  > Validate SHAKE output lengths in ACVP tooling (#3718)\n  > Clear unreported bytes written on early data reject (#3581)\n  > Zeroise on Windows for all build mode types (#3684)\n  > aws-lc-provider Refactors (#3694)\n  > Reject critical CRL distribution points when CRL checking is disabled (#3652)\n  > Preserve the TLS 1.3 cipher policy when a cipher setter fails (#3638)\n  > Fix use-after-free in copied AES key-wrap contexts (#3711)\n  > feat(tool-openssl): Accept x509 -CAcreateserial for OpenSSL compatiility (#3709)\n  > Return the default section from NCONF_get_section(conf, NULL) (#3732)\n  > Update security.md (#3734)\n  > For distrusted SPKIs, change error code to rejected (#3733)\n  > Don't crash on deep copy error in EC_GROUP_new and fix wrong time zone offset calculation (#3731)\n  > test(tool-openssl): Cover dgst -r -binary precedence and clean up temp dir (#3729)\n  > Normalize trailing dot in email name constraints (#3650)\n  > Validate SHAKE MCT length inputs (#3719)\n  > CI: stop giving containers the Docker socket and PR-run credentials (#3572)\n  > Publish a failure metric from the nightly BSD CI run (#3692)\n  > feat(tool-openssl): Add dgst -r coreutils output flag (#3703)\n  > Fix wrapper escape in tool-openssl rand (#3690)\n  > Apply the name-constraints CN fallback to the end-entity certificate only (#3603)\n  > Harden ChaCha20-Poly1305 EVP_CIPHER state handling (#3644)\n  > Pin MySQL CI to 26.10.0 and sort release tags by version (#3714)\n  > Check for int overflow in ASN1_STRING_print_ex and X509_NAME_print_ex output lengths (#3629)\n  > fix(ssl): check handshake state in ClientHello getters (#3602)\n  > [ci] fix: Make s_client TLS 1.1 integration tests self-contained (#3687)\n  > Make NEON SHA3 assembler probe robust to -march overrides in CFLAGS (#3655)\nSubmodule mountpoint-s3-crt-sys/crt/s2n-tls e7ce83a27..036986196:\n  > fix: suppress clang-tidy warnings for test macros (#6170)\n  > test: compare s2n_psk_parameters fields instead of raw bytes (#6169)\n  > chore: bindings release 0.3.48 (#6168)\n  > perf: reuse hybrid key as standalone classical key share (#6129)\n  > fix: Revert throughput default change (#6167)\n  > ci: add AI security review workflow (#6159)\n  > chore: version bump s2n-tls-metrics-subscriber and s2n-tls-metrics-schema (#6165)\n  > fix: (bindings/rust) use as_mut_ptr for recv buffers passed to C (#6158)\n  > fix: Several github actions updates causing CI failures (#6164)\n  > build(deps): bump cross-platform-actions/action from 1.6.0 to 1.7.0 in /.github/workflows in the all-gha-updates group across 1 directory (#6151)\n  > fix: prevent hostname callback switch when set_config fails (#6144)\n  > fix(bindings): avoid assuming receive buffers are initialized (#6156)\n  > refactor(unit-test): use pipes for synchronization (#6157)\n  > fix: remove SHA-1 signatures from 20261021 security policies (#6153)\n  > ci: add clang-tidy to linting (#6057)\n  > chore: s2n-tls rust bindings release v0.3.47 (#6145)\n  > fix: s2n_set_server_name should clear the previous SNI (#6136)\n  > fix: config build shouldn't reloads system cert after wipe_trust_store (#6134)\n```\n\n</details>\n\n---\n\nBy submitting this pull request, I confirm that my contribution is made\nunder the terms of the Apache 2.0 license and I agree to the terms of\nthe [Developer Certificate of Origin\n(DCO)](https://developercertificate.org/).\n\n---------\n\nSigned-off-by: Yerzhan Mazhkenov <20302932+yerzhan7@users.noreply.github.com>",
          "timestamp": "2026-11-18T16:13:26Z",
          "tree_id": "098127a429b80927540105d719e4f89985feb260",
          "url": "https://github.com/awslabs/mountpoint-s3/commit/d1045f2aa9bef19903219296b71775ac3ebd568a"
        },
        "date": 1795027552333,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5046.67314453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4513.4541015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5917.926367187501,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 108.4873046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 154.43837890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 107.6904296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 142.38779296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 26.058984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 37.5482421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 25.12138671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 35.52119140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6421.6896484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 543.4994140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5391.321484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 535.28701171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1708.13095703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 137.35224609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1465.80478515625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1267.35400390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 130.81982421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 2048.05009765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1157.9287109375,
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
        "date": 1795459261750,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5169.309765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4508.84296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5877.15126953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 113.38564453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 157.305859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 109.29169921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 143.68818359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 27.94697265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 37.5294921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 26.13974609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 35.6169921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6037.84208984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 542.05986328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5294.8544921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 539.6123046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1751.116796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 128.096875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1655.07607421875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1451.859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 134.16005859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1461.12705078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1097.5255859375,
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
        "date": 1795460790237,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5125.50595703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4506.6994140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5934.483789062499,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 109.1353515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 156.66005859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 108.14814453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 143.1037109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 27.643359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.0490234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 25.462890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.44873046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6458.790625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 545.28115234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5334.173828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 534.61357421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1938.58232421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 137.69658203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1615.67294921875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1241.3107421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 134.5525390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1959.03896484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 911.6615234375,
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
        "date": 1795715811868,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5121.92001953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4543.31806640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5880.53076171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 112.98671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 158.30869140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 111.34326171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 144.8701171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 27.79853515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.95068359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 26.53583984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.256640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6167.84580078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 543.58896484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5291.5181640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 541.67939453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1624.27626953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 139.81650390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1591.3431640625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1481.9189453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 137.98466796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1852.68154296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 970.8810546875,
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
        "date": 1795720766647,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5075.1037109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4505.41142578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5881.349609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 110.69716796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 155.724609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 108.74560546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 143.53740234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 26.19423828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.5732421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 26.103515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.008984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6222.92333984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 541.23662109375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5326.92734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 535.71279296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1948.3955078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 130.86298828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1584.8673828125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1406.96953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 134.71767578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1742.84296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1013.20703125,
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
        "date": 1796046119656,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5278.033203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4591.717480468749,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5839.550683593749,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 112.53046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 162.02548828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 109.86201171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 146.1283203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 28.00322265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.76728515625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 25.68349609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.858203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6358.66083984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 553.3583984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5300.848828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 542.3541015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1810.58916015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 138.98740234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1490.296484375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1330.10458984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 133.8865234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 2082.169140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1155.05244140625,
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
        "date": 1796050079089,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5126.6421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4553.46640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5866.8087890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 118.84912109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 162.1888671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 118.83408203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 147.0203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 29.34609375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 40.4607421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 28.4291015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.27470703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6070.533203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 548.021484375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5220.96181640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 542.6572265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1858.66513671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 138.72041015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1583.8056640625,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1487.9498046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 132.790234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1394.75478515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1172.6263671875,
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
        "date": 1796053159517,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5108.41806640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4555.024707031251,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5943.04208984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 120.9830078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 158.331640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 116.5466796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 143.7001953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 26.5892578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.07734375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 28.0314453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 37.2984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6122.144140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 542.48720703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5262.935546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 541.13349609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1697.07373046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 132.72041015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1526.87021484375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1411.5248046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 133.8744140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 2071.23857421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 970.48828125,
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
        "date": 1796055112058,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5038.7830078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4587.19833984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5842.77080078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 118.81083984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 157.61015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 116.15673828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 144.33701171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 29.46689453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.63388671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 28.1287109375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 35.72578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6343.8748046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 545.00927734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5233.1916015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 537.29462890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1628.9228515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 130.82236328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1519.27724609375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1412.875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 134.37578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1405.6931640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 943.49794921875,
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
        "date": 1796058474253,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5093.35859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4575.35078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5941.23583984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 115.5775390625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 155.5166015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 115.90673828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 142.9623046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 27.7830078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.18251953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 27.84296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 35.9525390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6397.54892578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 544.16171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5333.1330078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 537.78681640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1486.932421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 133.30380859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1875.15615234375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1455.60888671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 130.5673828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1432.0947265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1074.7552734375,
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
        "date": 1796060649568,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5083.013671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4550.770214843749,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5957.164160156251,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 118.06142578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 160.61015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 116.74716796875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 146.11015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 28.01826171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.99296875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 27.20498046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 37.35205078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6250.923046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 546.73466796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5271.01357421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 540.1236328125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1799.90947265625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 131.69345703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1763.15751953125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1397.85029296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 132.564453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1536.3380859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1104.60517578125,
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
        "date": 1796066209300,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5119.81494140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4483.060742187499,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5894.970703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 108.9921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 155.95244140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 106.17705078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 141.253125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 26.28486328125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.6544921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 24.76357421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.27509765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6332.849609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 542.27509765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5318.45068359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 536.08173828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1918.0013671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 131.069140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1692.8564453125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1486.12568359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 134.28251953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1898.046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1177.5658203125,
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
        "date": 1796658587217,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5034.9619140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4539.7962890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5898.85048828125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 112.45693359375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 159.462890625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 108.022265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 145.9908203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 26.5345703125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.7931640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 26.4873046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.0587890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6339.47705078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 544.983203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5293.445703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 543.0193359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1768.50048828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 130.79423828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1512.4673828125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1253.69228515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 128.7166015625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1472.11181640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 967.04423828125,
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
        "date": 1796660100603,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5020.02958984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4488.2708984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5880.77197265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 119.6419921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 157.4072265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 115.826953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 144.18388671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 28.77255859375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 39.60234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 29.11953125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.0642578125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6151.235546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 522.40283203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5304.8501953125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 528.84833984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1841.2921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 133.71005859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1525.4544921875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1440.23310546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 132.9794921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1655.05439453125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1066.07451171875,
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
        "date": 1796667368326,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5187.18056640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4508.3716796875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5904.5517578125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 108.61865234375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 156.483984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 107.72705078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 141.6634765625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 26.341015625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 38.20830078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 26.2640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 35.83779296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6353.77333984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 543.82783203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5340.96552734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 533.15263671875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1942.828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 137.77900390625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1586.7833984375,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1477.244140625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 131.54208984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1454.95224609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1221.61279296875,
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
        "date": 1796671044159,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5195.99755859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4513.378710937501,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5863.40947265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 112.9826171875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 158.7896484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 109.22060546875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 144.92197265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 26.61884765625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 39.3453125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 27.16181640625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.5078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6576.06279296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 552.0455078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5321.058203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 543.87509765625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 1717.83056640625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 134.1630859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1628.7201171875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1469.6060546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 132.55380859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1848.4701171875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1158.5611328125,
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
        "date": 1796676876125,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5105.112011718749,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4488.362890625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5897.721484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 110.38046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 157.0208984375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 107.7771484375,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 144.11572265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 25.81357421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 37.513671875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 25.32119140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.80908203125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6523.93349609375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 543.57470703125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5373.5294921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 537.33115234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 2127.53623046875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 139.585546875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1538.8857421875,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1292.703515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 131.96982421875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 1534.23984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1133.95390625,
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
        "date": 1796678964155,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "sequential_read,sequential_write_four_threads",
            "value": 5158.33955078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_two_threads,sequential_write_two_threads",
            "value": 4493.9677734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads,sequential_write",
            "value": 5860.27197265625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io",
            "value": 121.70205078125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_direct_io_small_file",
            "value": 160.6921875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads",
            "value": 117.64033203125,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_four_threads_small_file",
            "value": 145.9140625,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io",
            "value": 29.67998046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_direct_io_small_file",
            "value": 39.42607421875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read",
            "value": 27.5748046875,
            "unit": "MiB/s"
          },
          {
            "name": "random_read_small_file",
            "value": 36.74228515625,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io",
            "value": 6353.854296875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_direct_io_small_file",
            "value": 549.7177734375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads",
            "value": 5289.993359375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_four_threads_small_file",
            "value": 541.88173828125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io",
            "value": 2081.51865234375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_direct_io_small_file",
            "value": 142.12333984375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read",
            "value": 1499.66611328125,
            "unit": "MiB/s"
          },
          {
            "name": "seq_read_skip_17m",
            "value": 1397.32705078125,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_read_small_file",
            "value": 132.87919921875,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write_direct_io",
            "value": 2043.80859375,
            "unit": "MiB/s"
          },
          {
            "name": "sequential_write",
            "value": 1016.1546875,
            "unit": "MiB/s"
          }
        ]
      }
    ]
  }
}