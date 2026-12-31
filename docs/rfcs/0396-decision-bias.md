# RFC 0396. Correct residuals across the whole decision tree

RFC 0395 reached only directional copy decisions. Can a
variance-normalized correction also reduce the cost of rank
and length decisions without a copy? Unlike RFC 0265, retain
the original probability as an offset instead of estimating
a new frequency. Keep the DS93 path and training unchanged.
Feed its final zero probability to the RFC 0393 integer cell.
Update after coding with that unadjusted input and the actual
zero outcome. Never feed corrected probabilities back into
the original predictors.

Use the existing 32 decision groups. Compare one cell per
group (Group), sixteen equal probability bins per group
(Bins) and a rotating sixteen-cell control per group (Rotate).
Use private DG96, DB96 and DR96 streams. Allocate 512 cells
per arm. Pin the same prior and cap. Compare complete streams
against DS93 under RFC 0395 conditions. Advance the smaller
of Group and Bins only if it beats DS93 and Rotate on the
development sum and DS93 on two windows. Require both transfer
sums to beat both controls. Use the same timing and accuracy
gates. No tensor, stable format or corpus changes.

## Decision

Bins saved 291, 132 and 192 bytes against DS93. All three
timing comparisons passed. Retain for full validation. See
the [report](../../research/experiments/2026-12-31-support.md).
