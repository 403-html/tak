# RFC 0064: Replace row-blend division with exact reciprocals

- Status: Rejected at the paired speed gate
- Date: 2026-11-30
- Scope: Shared TK32 probability arithmetic
- Format change: None

For a TK32 row, the denominator d is 4 through 4,612 inclusive.
The numerator n is nonnegative and less than 2^64. Store the
compile-time reciprocal floor((2^64 - 1) / d) for each valid
denominator. Let q be the upper 64 bits of n times this
reciprocal. The reciprocal underestimates 2^64 / d by at most
one. Since n is smaller than 2^64, q is either floor(n / d) or
one less. Add one exactly when n minus q times d is at least d.

This computes the original quotient for every valid row and
changes no model state. The table is fixed code data. The
artifact does not need to carry any reciprocal values.

Compare against RFC 0061 on the four frozen RFC 0056 streams.
Require exact restoration and byte-identical encoding. Use one
warm-up and five paired runs with alternating order. Require
positive savings in summed median decode-and-compare time on
each input, at least 2% overall, no individual stream more than
2% slower, and less than 1 GiB peak RSS. If the screen passes,
verify the full retained enwik9 artifact.

## Result

The sum of medians falls 4.191% on enwik9 and rises 3.137%
on held-out reymont. Overall it falls 1.645%. The 16-probe
reymont stream also exceeds the individual slowdown cap.
All decodes restore exactly and the candidate encoders
reproduce all four streams. Reject the candidate.

[Experiment report](../../research/experiments/2026-11-30-reciprocal-row-blend.md)
