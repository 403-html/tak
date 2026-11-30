# RFC 0062: Use narrow division for bounded TK32 row blends

- Status: Rejected at the paired speed gate
- Date: 2026-11-30
- Scope: Shared probability arithmetic
- Format change: None

TK32 blends each row prefix with a prior by integer division.
The denominator is bounded by the sum of the row's total and
its singleton weight. The numerator fits in 32 bits for many
rows. Test a checked conversion and 32-bit division on that
path, with the existing 64-bit division for larger numerators.
The two paths compute the exact same quotient.

Use RFC 0061 as the control. Use the two RFC 0056 encoder
profiles on the frozen 8 MiB enwik9 window and Silesia reymont.
Use one warm-up and five paired decode-and-compare runs per
stream. Require exact restorations and reproduction of the
frozen encodes, at least 2% lower sum of decode medians across
both inputs, positive improvement on each input, no individual
stream more than 2% slower, and less than 1 GiB peak process RSS.
On success, verify the retained full enwik9 stream.

## Result

The sum of decode medians rises 2.616% on reymont and 0.807%
on the enwik9 window. All 48 decodes restore exactly and
the candidate reproduces each encoder artifact. Reject the
width check and stop before full-file decoding.

[Experiment report](../../research/experiments/2026-11-30-narrow-prefix-division.md)
