# TK32 populated frequency group mask

[RFC 0057](../../docs/rfcs/0057-tk32-populated-group-mask.md)
records populated groups in a 16-bit mask. This speeds context
replacement inside the shared encoder and decoder. The
probability arithmetic and TK32 fields are the same.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 1.961 | 3.379 | 59,884 | 1.798 | 3.686 | 59,884 |
| reymont, 64 probes | 1,335,740 | 1.869 | 3.545 | 59,952 | 1.713 | 3.870 | 60,012 |
| enwik9 window, 16 probes | 2,376,688 | 2.937 | 2.856 | 50,156 | 2.769 | 3.029 | 50,156 |
| enwik9 window, 64 probes | 2,358,044 | 3.298 | 2.543 | 50,276 | 3.054 | 2.746 | 50,284 |

Median times include decode and streaming byte comparison.
The sum falls by 8.367% on reymont and 6.606% on the 8 MiB
enwik9 window. All 48 decodes pass exact comparison. Candidate
encoders reproduce the four frozen artifacts byte for byte.
No full encode time was measured in this increment.

## Reproduction

Use the four frozen artifacts and the pipeline from
[RFC 0056's experiment](2026-11-30-tk32-search-profiles.md).
The encoder commands are `encode-variable-order-match-chain`
and `encode-variable-order-wide-chain`. Use the RFC 0056 build
(`05470bbaedf57befae7d64af6a0ebcb67f66e090`) as the control.
Build the candidate with the mask. Run one warm-up and five
measured repetitions per decoder per artifact. Run the candidate
first for repetitions 0, 2, and 4 and the control first for
repetitions 1, 3, and 5. Exclude warm-ups from medians and
peak RSS. Verify both pipelines with the input as output limit.

Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64), three visible
logical CPUs, two-CPU quota, 10,207,480 KiB visible RAM, 8 GiB
cgroup limit, Rust 1.85.0, Python 3.12.14, and one codec thread.

- [Raw paired trials](../../benchmarks/reports/raw/2026-11-30-tk32-populated-group-mask-screen.tsv)

## Full enwik9 verification

The input and 237,012,080-byte artifact match the RFC 0055
digests. The candidate decoder restores all 1,000,000,000 bytes
and passes the streaming comparison with the output limit set
to 1,000,000,000. Decode and compare take 291.278 s
(3.433 MB/s), with 113,864 KiB peak process RSS.
The fresh RFC 0056 control takes 367.216 s
(2.723 MB/s) with 113,888 KiB peak
process RSS. Run each decoder once, candidate first. The earlier
RFC 0056 verification took 285.904 s. Use the repeated window
screen for matched median timing. Full-file measurements are
single-run checks.

The artifact is 21,337,884 bytes above xz -9 and 40,012,080
bytes above the nominal 197 MB M2 ceiling.

- [Full frozen-stream result](../../benchmarks/reports/raw/2026-11-30-tk32-populated-group-mask-enwik9.tsv)
