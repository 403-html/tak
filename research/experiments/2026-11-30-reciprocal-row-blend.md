# Exact reciprocal division in TK32 row blends

[RFC 0064](../../docs/rfcs/0064-reciprocal-row-blend.md) replaces
a dynamic row-prefix division with a table lookup, a wide product,
and a single quotient correction.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 1.838 | 3.606 | 59,884 | 1.933 | 3.429 | 59,912 |
| reymont, 64 probes | 1,335,740 | 1.575 | 4.208 | 59,876 | 1.587 | 4.176 | 59,904 |
| enwik9 window, 16 probes | 2,376,688 | 3.254 | 2.578 | 50,284 | 3.010 | 2.787 | 50,252 |
| enwik9 window, 64 probes | 2,358,044 | 3.155 | 2.659 | 50,220 | 3.131 | 2.679 | 50,308 |

The sum of medians falls 4.191% on enwik9 and rises 3.137%
on held-out reymont. The overall 1.645% reduction falls
short of 2%. The 16-probe reymont stream also exceeds
the 2% cap on individual slowdowns. All 48 decodes restore
exactly and the four streams reproduce byte for byte.
Reject the candidate at the speed gate.

## Reproduction

Use commit `58cd21a`. In `Row::blend_prefix`, compute the
original numerator in u64. Use a static array with 4,613
u64 entries, set entries 4 through 4,612 to `u64::MAX / d`
at compile time, and leave the earlier entries zero. Multiply
the numerator by the selected entry using u128. Take the
upper 64 bits, then apply the single correction in the RFC.
Convert the exact quotient to u32. Keep row update and
probability rounding identical to the control.

Use the [RFC 0061 experiment](2026-11-30-direct-binary-range-split.md)
inputs and pipeline. Run one warm-up and five paired timed
runs per stream, with candidate first on repetitions 0, 2
and 4. Exclude warm-ups from medians and peak RSS. Time
streaming decode and byte comparison. Linux 6.18.57,
Intel Xeon Platinum 8573C (x86-64), three visible logical
CPUs, two-CPU quota, 10,207,480 KiB visible RAM, an 8 GiB
cgroup limit, Rust 1.85.0, Python 3.12.14, and one codec thread.

- [Raw paired trials](../../benchmarks/reports/raw/2026-11-30-reciprocal-row-blend.tsv)
