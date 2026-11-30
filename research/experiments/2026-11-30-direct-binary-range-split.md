# Direct binary range splitting in TK32

[RFC 0061](../../docs/rfcs/0061-direct-binary-range-split.md)
uses the midpoint of the existing interval to decode equally
probable remainder bits. This preserves the existing split
and renormalization, including odd interval widths.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 1.807 | 3.669 | 59,876 | 1.746 | 3.797 | 59,884 |
| reymont, 64 probes | 1,335,740 | 1.782 | 3.719 | 59,884 | 1.673 | 3.960 | 60,012 |
| enwik9 window, 16 probes | 2,376,688 | 2.861 | 2.932 | 50,284 | 2.847 | 2.946 | 50,128 |
| enwik9 window, 64 probes | 2,358,044 | 2.768 | 3.031 | 50,284 | 2.749 | 3.051 | 50,156 |

The decoder and streaming comparison take 2.2% less time
in the sum of medians. Reymont improves 4.726% and enwik9
improves 0.589%. Every stream restores exactly in all 48 runs.
All four candidate encodes are byte-identical to the frozen
streams. No encode speed measurement was made.

## Reproduction

Use commit `f4c4207` for the control and the RFC 0061 decoder
for the candidate. Use the same four frozen streams and pipeline
from the [RFC 0057 experiment](2026-11-30-tk32-populated-group-mask.md).
Record time and peak process RSS of streaming decode and comparison.
Use one warm-up and five paired timed repetitions. Run the candidate
first for repetitions 0, 2, and 4, and the control first for 1, 3,
and 5. Exclude warm-ups from the medians and reported peak RSS.

Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64), three visible
logical CPUs, two-CPU quota, 10,207,480 KiB visible RAM, 8 GiB
cgroup limit, Rust 1.85.0, Python 3.12.14, and one codec thread.

- [Raw paired trials](../../benchmarks/reports/raw/2026-11-30-direct-binary-range-split-screen.tsv)

## Full enwik9 verification

The full artifact and input match the RFC 0055 digests. The
candidate decodes and compares every one of the 1,000,000,000
bytes using the existing output limit and CRC. Decode and
comparison take 301.008 s (3.322 MB/s)
with 113,972 KiB peak process RSS. Use the paired window medians
for comparative timing. The full-file result is from one run,
and the recorded RFC 0057 full verification took 291.278 s.

The 237,012,080-byte artifact is 21,337,884 bytes above
xz -9 and 40,012,080 bytes above the 197 MB M2 ceiling.

- [Full frozen-stream result](../../benchmarks/reports/raw/2026-11-30-direct-binary-range-split-enwik9.tsv)
