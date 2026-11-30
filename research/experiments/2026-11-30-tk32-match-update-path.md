# Skipping literal bookkeeping during TK32 match updates

[RFC 0067](../../docs/rfcs/0067-tk32-match-update-path.md)
uses a dedicated update for bytes copied from a match.
The phase model maintains the same baseline counts and
history. The variable-order wrapper maintains the same
context rows. Literal cache clearing remains in the phase
transition and literal update paths.

## Initial paired screen

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 1.923 | 3.446 | 59,884 | 1.857 | 3.570 | 59,884 |
| reymont, 64 probes | 1,335,740 | 1.952 | 3.395 | 59,868 | 1.763 | 3.759 | 59,956 |
| enwik9 window, 16 probes | 2,376,688 | 3.333 | 2.517 | 50,156 | 2.704 | 3.102 | 50,284 |
| enwik9 window, 64 probes | 2,358,044 | 3.079 | 2.725 | 50,284 | 3.155 | 2.659 | 50,156 |

The median sum drops 6.597% on held-out reymont and
8.614% on enwik9. The 64-probe enwik9 stream exceeds
the 2% slowdown cap. All 48 decodes restore exactly and
candidate encoders reproduce all four artifacts.

## Reproduction

Use `dd2acc1` as control and RFC 0067 as candidate.
Use the frozen streams from the [RFC 0061 experiment](2026-11-30-direct-binary-range-split.md).
Call the checked-in paired runner on each stream and
reproduce each artifact with the candidate encoder.

```console
benchmarks/runners/run-tk32-decode-pairs.sh CONTROL CANDIDATE INPUT ARTIFACT
```

The runner compares exact bytes and times decode and
streaming comparison. The table excludes warm-ups.
Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64), three
visible logical CPUs, two-CPU quota, 10,207,480 KiB visible
RAM, 8 GiB cgroup limit, Rust 1.85.0, Python 3.12.14,
and one codec thread.

- [Initial raw trials and binary digests](../../benchmarks/reports/raw/2026-11-30-tk32-match-update-path-initial.tsv)

## Confirmation and pooled timing

[RFC 0068](../../docs/rfcs/0068-confirm-tk32-match-update.md)
repeats the same screen with the frozen binaries and artifacts.
The 64-probe enwik9 regression does not repeat. Both encoders
again reproduce their streams. The table pools ten measured
runs per decoder and artifact, excluding both warm-up rounds.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 1.914 | 3.462 | 59,884 | 1.827 | 3.628 | 59,884 |
| reymont, 64 probes | 1,335,740 | 1.762 | 3.761 | 60,012 | 1.727 | 3.837 | 59,956 |
| enwik9 window, 16 probes | 2,376,688 | 2.950 | 2.844 | 50,156 | 2.638 | 3.180 | 50,284 |
| enwik9 window, 64 probes | 2,358,044 | 2.891 | 2.902 | 50,284 | 2.731 | 3.072 | 50,220 |

Repeat-only summed median reductions are 2.183% on reymont
and 5.750% on enwik9. The pooled reductions are 3.327% and
8.080%, respectively. Both evaluations pass. All 96 decodes
restore byte for byte. Encoder speed was not measured.

- [Confirmation raw trials](../../benchmarks/reports/raw/2026-11-30-tk32-match-update-path-confirmation.tsv)

## Full enwik9 verification

The full artifact and input match the RFC 0055 digests. The
candidate decodes and compares every one of the 1,000,000,000
bytes using the existing output limit and CRC. Decode and
comparison take 265.837 s (3.762 MB/s)
with 114,156 KiB peak process RSS. The previous recorded
verification took 301.008 s. Each full-file timing is a
single run. Use the paired window medians for comparative timing.

The 237,012,080-byte artifact is 21,337,884 bytes above
xz -9 and 40,012,080 bytes above the 197 MB M2 ceiling.

- [Full frozen-stream result](../../benchmarks/reports/raw/2026-11-30-tk32-match-update-path-enwik9.tsv)
