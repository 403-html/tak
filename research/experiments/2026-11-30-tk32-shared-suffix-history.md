# Shared suffix history in TK32

[RFC 0075](../../docs/rfcs/0075-tk32-shared-suffix-history.md)
tests one rolling suffix for the exact-match predictor and
the variable-order wrapper. The wrapper reads the suffix
before the predictor observes the next byte. Its row update
still uses the prior bytes. The row iterator stops at order 6,
even when the shared suffix contains seven or eight bytes.

## Paired screen

| Input and probes | Complete bytes | Wall s, control / candidate | MB/s, control / candidate | CPU s, control / candidate | Peak KiB, control / candidate |
|---|---:|---:|---:|---:|---:|
| enwik9 window, 16 | 2,376,688 | 3.583 / 3.379 | 2.341 / 2.483 | 3.566 / 3.360 | 42,092 / 42,096 |
| enwik9 window, 64 | 2,358,044 | 2.873 / 2.973 | 2.920 / 2.822 | 2.862 / 2.959 | 41,964 / 42,096 |
| reymont, 16 | 1,363,213 | 2.043 / 2.089 | 3.244 / 3.172 | 2.036 / 2.084 | 51,820 / 51,824 |
| reymont, 64 | 1,335,740 | 1.962 / 2.068 | 3.378 / 3.204 | 1.957 / 2.065 | 51,820 / 51,760 |

The 16-probe enwik9 stream improves by 5.697% in wall time.
The 64-probe enwik9 stream slows by 3.453%, and the two
held-out reymont streams slow by 2.273% and 5.442%.
CPU times show the same pattern. The candidate fails the
2% regression cap. Every decode restores exactly and all
four candidate re-encodes reproduce the artifacts. Reject
the change before full enwik9 verification.

## Reproduction

Build the control at `a0bb932` and the candidate with the
shared suffix. The frozen control binary was built from
the same Rust sources and Cargo inputs before the merge of
PR 56. Use the 16- and 64-probe streams in
[RFC 0073](2026-11-30-tk32-compact-match-table.md).
The enwik9 window contains 8 MiB starting at byte
124,999,680. Reymont is a separate held-out file.

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
taskset -c 0 benchmarks/runners/run-tk32-decode-pairs.sh CONTROL CANDIDATE INPUT ARTIFACT
```

The runner sets the output limit to the input size and
times decode and byte comparison together. Exclude one
warm-up per arm from five measured pairs. Report median
wall time, median user plus system CPU time, and maximum
measured process RSS. Re-encode each input with the
candidate and compare the entire artifact.

The host used Linux 6.18.57, an Intel Xeon Platinum 8573C
(x86-64), three visible logical CPUs, a two-CPU quota,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
The comparison pipeline used logical CPU 0 with one
codec thread. The build used Rust 1.85.0 and the runner
used Python 3.12.14.

- [Raw paired trials](../../benchmarks/reports/raw/2026-11-30-tk32-shared-suffix-history.tsv)
