# Validating the history distance once per TK32 match

[RFC 0070](../../docs/rfcs/0070-tk32-match-window-copy.md) checks
the history distance once and separates the growing and full
parts of each match copy.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 1.965 | 3.373 | 59,884 | 1.829 | 3.624 | 59,888 |
| reymont, 64 probes | 1,335,740 | 1.651 | 4.013 | 60,012 | 1.724 | 3.845 | 59,888 |
| enwik9 window, 16 probes | 2,376,688 | 2.652 | 3.164 | 50,284 | 2.694 | 3.114 | 50,288 |
| enwik9 window, 64 probes | 2,358,044 | 2.507 | 3.346 | 50,156 | 2.529 | 3.317 | 50,288 |

The decode-and-compare median sum drops 1.766% on held-out
reymont and rises 1.250% on enwik9. The 64-probe reymont
stream also exceeds the 2% slowdown cap. All 48 decodes
restore exactly and all four candidate encodes reproduce.

## Reproduction

Use `c3b68f3` as control. In the candidate match loop,
validate that the distance is within the current window.
Set the source index to the initial window length minus
the distance. Use one loop for the first
`min(match_length, window_capacity - window_length)` bytes.
Advance the source index after each write in this loop.
Process any remaining bytes at the resulting fixed logical
index. Call the existing push and match update for every byte.

Use the four frozen [RFC 0067 streams](2026-11-30-tk32-match-update-path.md).
Run the paired runner once per artifact, including its warm-up
and five measured repetitions per arm. Seed no decoder state
outside the stream. Exclude warm-ups from medians and peak
process RSS. Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64),
three visible logical CPUs, two-CPU quota, 10,207,480 KiB
visible RAM, 8 GiB cgroup limit, Rust 1.85.0, Python 3.12.14,
and one codec thread.

- [Raw paired trials and binary digests](../../benchmarks/reports/raw/2026-11-30-tk32-match-window-copy.tsv)
