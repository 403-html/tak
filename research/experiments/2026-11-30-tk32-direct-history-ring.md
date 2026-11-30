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

## Confirmation and pooled screen

[RFC 0072](../../docs/rfcs/0072-confirm-tk32-history-ring.md)
repeats the initial procedure with the same encoder,
decoder, input, and artifact digests. The pooled medians
exclude both warm-up rounds and use ten runs per arm.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 2.293 | 2.890 | 59,892 | 2.219 | 2.987 | 59,976 |
| reymont, 64 probes | 1,335,740 | 1.747 | 3.793 | 60,012 | 1.772 | 3.739 | 59,936 |
| enwik9 window, 16 probes | 2,376,688 | 3.289 | 2.550 | 50,220 | 2.911 | 2.882 | 50,284 |
| enwik9 window, 64 probes | 2,358,044 | 3.147 | 2.666 | 50,232 | 3.265 | 2.569 | 50,284 |

Fresh summed medians increase 5.670% on held-out reymont
and 11.672% on enwik9. The pooled median sums fall 1.221%
and 4.048%, respectively, and the pooled 64-probe enwik9
stream exceeds the slowdown cap at 3.750%. Both gates fail.
All 96 decodes restore exactly and the frozen encodes
reproduce in both rounds. Reject the ring before full enwik9.

For the candidate, store history in a vector with a cursor
initially zero. Append while growing and replace the cursor
slot when full. Increment and wrap at the logical capacity.
Read matches at the write cursor minus distance, with the
same wrap modulus. Check the distance against live history
before reading and keep the output and model operations
from the control.

- [Confirmation paired trials](../../benchmarks/reports/raw/2026-11-30-tk32-direct-history-ring-confirmation.tsv)

## CPU-time diagnostic

Re-run the 64-probe enwik9 window with CPU time enabled in
the paired runner. Use the same two binaries and artifact,
one warm-up per arm, and five measured pairs. This follow-up
measures timing behavior after the rejection.

| Arm | Median elapsed s | Median MB/s | Median child CPU s | Elapsed range s | Peak KiB |
|---|---:|---:|---:|---:|---:|
| Control | 2.642 | 3.175 | 2.656 | 2.525–2.888 | 50,140 |
| Direct ring | 2.714 | 3.091 | 2.738 | 2.537–3.523 | 50,212 |

Child CPU time sums user and system time for the shell,
decoder, and byte comparator. The pipeline can use more
than one CPU at once. In these runs, the elapsed and CPU
medians both favor the control. All 12 comparisons pass.

- [Raw elapsed and CPU-time trials](../../benchmarks/reports/raw/2026-11-30-tk32-direct-history-ring-cpu-time.tsv)
