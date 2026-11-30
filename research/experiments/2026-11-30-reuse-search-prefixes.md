# Reusing TK32 binary-search prefixes

[RFC 0063](../../docs/rfcs/0063-reuse-search-prefixes.md) counts
only the symbols between the search lower bound and midpoint.
Candidate lower-bound prefixes persist only when the search
moves its lower bound. The baseline model and integer blend
compute the same cumulative boundary.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 1.674 | 3.959 | 60,012 | 1.621 | 4.089 | 59,868 |
| reymont, 64 probes | 1,335,740 | 1.684 | 3.937 | 59,884 | 1.722 | 3.848 | 59,888 |
| enwik9 window, 16 probes | 2,376,688 | 2.531 | 3.314 | 50,284 | 2.794 | 3.002 | 50,288 |
| enwik9 window, 64 probes | 2,358,044 | 2.515 | 3.335 | 50,284 | 2.418 | 3.470 | 50,288 |

All 48 decodes restore exactly and the candidate encoders
reproduce the frozen streams. The decode-and-compare median
sum drops by 0.424% on held-out reymont and grows by 3.285%
on enwik9. The 16-probe enwik9 stream slows by 10.390%.
Reject the candidate at the speed gate.

## Reproduction

Start from `58cd21a`. Keep an array of four u16 prefixes for
the active rows in `IntegerVariableOrder::symbol`. Clone the
prefix array at each step. Add the sums over `groups[start/16 ..
middle/16]` at aligned midpoints. Otherwise add the sums over
`counts[start .. middle]`. Use the trial counts in the exact
row blend. Copy the trial prefixes back when the lower
boundary advances. Keep the prior calculation and encoder
range path from the control.

Use the [RFC 0061 experiment](2026-11-30-direct-binary-range-split.md)
inputs and pipeline. Run one warm-up and five paired timed
runs per stream, with candidate first on repetitions 0, 2
and 4. Exclude warm-ups from medians and peak RSS. Time
streaming decode and byte comparison. Linux 6.18.57,
Intel Xeon Platinum 8573C (x86-64), three visible logical
CPUs, two-CPU quota, 10,207,480 KiB visible RAM, an 8 GiB
cgroup limit, Rust 1.85.0, Python 3.12.14, and one codec thread.

- [Raw paired trials](../../benchmarks/reports/raw/2026-11-30-reuse-search-prefixes.tsv)
