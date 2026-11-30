# Grouped adaptive TK32 bucket counts

[RFC 0066](../../docs/rfcs/0066-tk32-grouped-bucket-counts.md)
maintains group totals beside the existing counts. The decoder
seeks the group that contains the target cumulative count, then
scans within that group. The encoder sums cached whole groups
before its partial prefix. Count rescaling rebuilds the group
totals using the exact existing count update.

## Preliminary build

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 2.232 | 2.970 | 59,948 | 2.100 | 3.157 | 59,880 |
| reymont, 64 probes | 1,335,740 | 2.120 | 3.125 | 60,012 | 2.113 | 3.136 | 59,944 |
| enwik9 window, 16 probes | 2,376,688 | 3.131 | 2.679 | 50,220 | 2.996 | 2.800 | 50,280 |
| enwik9 window, 64 probes | 2,358,044 | 2.650 | 3.166 | 50,284 | 2.535 | 3.310 | 50,216 |

The sum of decode medians falls 4.334% on enwik9 and
3.201% on held-out reymont. The overall reduction is 3.847%.
All 48 decodes restore exactly, including warm-ups. The
candidate encoders reproduce all four frozen streams.
Encoder speed was not measured.

## Checked build

Clippy requires a checked conversion when initializing an
eight-count group. The conversion is bounded by the group
size. It changes the release binary digest. Re-run the
complete paired screen with the same gates.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 2.402 | 2.759 | 60,012 | 2.075 | 3.193 | 59,880 |
| reymont, 64 probes | 1,335,740 | 1.672 | 3.963 | 59,884 | 1.628 | 4.071 | 59,944 |
| enwik9 window, 16 probes | 2,376,688 | 2.676 | 3.134 | 50,284 | 2.891 | 2.901 | 50,152 |
| enwik9 window, 64 probes | 2,358,044 | 3.550 | 2.363 | 50,284 | 3.250 | 2.581 | 50,216 |

The sum of medians drops by 9.104% on held-out reymont
and 1.366% on enwik9. The 16-probe enwik9 stream slows by
8.0% and exceeds the individual slowdown cap. All 48
decodes restore exactly and the four encodes reproduce.
Reject this candidate at the speed gate.

## Reproduction

Use `dd2acc1` for the control and the RFC 0066 build for the
candidate. Keep four u16 group totals. Initialize each with
the number of symbols in its eight-count chunk. Convert
that size with a cast for the preliminary variant and
`u16::try_from` for the checked variant. In `symbol`, skip a
group when its cumulative upper bound is at or below the
target. Scan the selected chunk with the usual symbol loop.
In `range`, sum complete preceding groups and the smaller
prefix within the current group. Recompute all group totals
during rescaling and increment the selected group during
ordinary updates. Both variants use the same TK32 syntax. Use both RFC 0056
profiles on reymont and the enwik9 window at byte 124999680.
For each frozen artifact run the command below. The runner
records the binary and input digests and checks exact output.

```console
benchmarks/runners/run-tk32-decode-pairs.sh CONTROL CANDIDATE INPUT ARTIFACT
```

Decode includes the streaming byte comparison. Use one
warm-up and five measured repetitions per decoder and stream.
Candidate first on repetitions 0, 2, and 4. Exclude warm-ups
from medians and peak RSS. Linux 6.18.57, Intel Xeon Platinum
8573C (x86-64), three visible logical CPUs, two-CPU quota,
10,207,480 KiB visible RAM, 8 GiB cgroup limit, Rust 1.85.0,
Python 3.12.14, and one codec thread.

- [Preliminary paired trials and binary digests](../../benchmarks/reports/raw/2026-11-30-tk32-grouped-bucket-counts-screen.tsv)
- [Checked-build paired trials](../../benchmarks/reports/raw/2026-11-30-tk32-grouped-bucket-counts-checked.tsv)
