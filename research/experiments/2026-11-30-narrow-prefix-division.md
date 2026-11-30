# Narrow TK32 row-prefix division

[RFC 0062](../../docs/rfcs/0062-narrow-prefix-division.md) tests
a 32-bit division when the existing row numerator fits into
a u32. Larger numerators take the original 64-bit path.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 1.588 | 4.172 | 60,012 | 1.619 | 4.093 | 59,884 |
| reymont, 64 probes | 1,335,740 | 1.543 | 4.295 | 59,996 | 1.594 | 4.157 | 59,884 |
| enwik9 window, 16 probes | 2,376,688 | 2.420 | 3.467 | 50,156 | 2.480 | 3.383 | 50,284 |
| enwik9 window, 64 probes | 2,358,044 | 2.323 | 3.612 | 50,148 | 2.301 | 3.646 | 50,156 |

The sum of decode-and-compare medians rises 2.616% on held-out
reymont and 0.807% on enwik9. All 48 decodes restore exactly
and the candidate encoders reproduce all four frozen streams.
Reject the change and stop before full-file verification.

## Reproduction

Use commit `58cd21a` for the control. For the candidate, in
`Row::blend_prefix`, compute the same numerator in u64 and
the denominator in u32. Try `u32::try_from(numerator)`. On
success, divide two u32 values. On failure, divide the original
u64 numerator by the denominator widened to u64. Return the
quotient as u32 in either case.

Use the [RFC 0061 experiment](2026-11-30-direct-binary-range-split.md)
inputs and pipeline. Run one warm-up and five paired timed
runs per stream. Candidate first on repetitions 0, 2 and 4.
Exclude warm-ups from medians and peak RSS. Time streaming
decode and byte comparison. Linux 6.18.57, Intel Xeon Platinum
8573C (x86-64), three visible logical CPUs, two-CPU quota,
10,207,480 KiB visible RAM, 8 GiB cgroup limit, Rust 1.85.0,
Python 3.12.14, and one codec thread.

- [Raw paired trials](../../benchmarks/reports/raw/2026-11-30-narrow-prefix-division.tsv)
