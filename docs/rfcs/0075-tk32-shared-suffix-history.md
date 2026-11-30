# RFC 0075: Share TK32 suffix history across context models

- Status: Rejected at the paired timing gate
- Date: 2026-11-30
- Scope: Encoder and decoder implementation
- Format change: None

The exact-match predictor and its variable-order wrapper
shift the same byte into separate suffix histories on every
literal and copied byte. Read the predictor's suffix and
length when selecting variable-order rows. Update those
rows before advancing the predictor so they still see the
prior bytes. The wrapper uses orders 3 through 6, so a
length of 7 or 8 selects the same rows as a length of 6.

Test whether removing the second shift and length update
saves decode time. Compare with RFC 0073 on the same
complete 16- and 64-probe artifacts from the enwik9 window
and held-out reymont. Pin the comparison pipeline as in RFC
0074. Run one warm-up and five measured pairs per stream.
Require byte-identical decodes and re-encodes, peak RSS
below 1 GiB, at least 2% less time across the four medians
in both wall and CPU time, and no individual regression
above 2% by either measure. Verify full enwik9 if the paired
screen passes.

## Result

All 48 decodes and four re-encodes match byte for byte.
Three streams exceed the timing regression cap. Keep the
existing separate histories.

[Experiment report](../../research/experiments/2026-11-30-tk32-shared-suffix-history.md)
