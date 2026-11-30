# Direct history-ring writes in TK32

[RFC 0071](../../docs/rfcs/0071-tk32-direct-history-ring.md)
uses a bounded vector and advances a cursor once per
decoded byte. When history reaches its logical capacity,
the cursor selects the oldest slot to overwrite.

## Initial paired screen

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 2.300 | 2.882 | 59,892 | 2.360 | 2.809 | 59,976 |
| reymont, 64 probes | 1,335,740 | 1.837 | 3.608 | 60,012 | 1.720 | 3.853 | 59,884 |
| enwik9 window, 16 probes | 2,376,688 | 3.456 | 2.427 | 50,220 | 2.668 | 3.144 | 50,284 |
| enwik9 window, 64 probes | 2,358,044 | 2.844 | 2.949 | 50,232 | 2.592 | 3.236 | 50,284 |

The summed medians fall 16.511% on enwik9 and 1.374%
on held-out reymont. The 16-probe reymont result exceeds
the 2% slowdown cap. Every decode restores exactly and
candidate encoders reproduce all four frozen streams.

Both inputs fit inside the 64 MiB history ceiling. These
measurements cover the growing window. A unit test checks
oldest and newest references across cursor wrap and checks
rejection of distances outside the live history.

## Reproduction

Use `c3b68f3` as control. Use the frozen artifacts and
input split from the [RFC 0067 experiment](2026-11-30-tk32-match-update-path.md).
Time both decoders with the same byte comparison pipeline.

```console
benchmarks/runners/run-tk32-decode-pairs.sh CONTROL CANDIDATE INPUT ARTIFACT
```

The runner starts with one warm-up per arm, then makes
five timed runs. Exclude warm-ups from medians and peak
memory. Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64),
three visible logical CPUs, two-CPU quota, 10,207,480 KiB
visible RAM, 8 GiB cgroup limit, Rust 1.85.0, Python 3.12.14,
and one codec thread.

- [Initial paired trials](../../benchmarks/reports/raw/2026-11-30-tk32-direct-history-ring-initial.tsv)
