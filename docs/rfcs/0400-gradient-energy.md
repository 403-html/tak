# RFC 0400. Limit large online updates

For the unrounded DB96 logistic update, a repeated feature
vector x changes its own score by error times sum(x²) divided
by 2^30 before the inverse table. The same prediction error
can therefore cause very different changes. Does limiting
high-energy updates improve coding more than slowing all
updates equally?

Preserve DB96 contexts, tensor state equations, both calibrations
and arithmetic coder. Scale the signed error before training
the three linear predictors. Compare the original with half
speed (Half) and two integer limits (Limit and Tight). For
a limit L of 2^24 or 2^22 respectively, use
trunc(error * L / max(L, sum(x²))). Use 64-bit intermediates.
Keep the original integer update and clipping afterwards.
No new model state or side information. Private markers DH00,
DL00 and DT00 with matching R markers.

First compare complete RFC 0399 development streams. Require
the smaller normalized arm to beat both controls in total
and DB96 on two windows before testing transfer. If Half
wins against all arms on total and beats DB96 on two windows,
advance Half as a separate fixed-rate result. Require smaller
endpoint and Calgary sums against DB96 and the same exactness,
1 GB and 10% median decoder time gates as RFC 0396 before full
validation. Report the 10,000,000-byte objective only on a full
artifact. A pilot cannot establish it.

## Decision

Reject all three. Limit added 24 development bytes, Tight
added 1,119 and Half added 2,095. Stop before transfer.
See the [report](../../research/experiments/2026-12-31-structure.md).
