# RFC 0342. Track when the newest successor overrides older matches

Identical suffixes can recur after a change of topic. The last
successor may then predict the next rank better than older
examples. Repeated changes in which estimate wins across visits
to a decision group are invisible to an adjacent-byte bigram.

Use RFC 0340 middle. For each rank split select the longest bank
with at least two eligible successors. Predict the left half from
the newest eligible successor and separately from all other
eligible successors in that bank. Use half-count smoothing.
When the two predictions favor opposite sides, carry a rank-two
state over disagreements for that depth and decision group.
Start with equal mass. Apply the RFC 0174 emission and symmetric
transition after coding. Use its prior mixture as one extra
half-stretched input. Use zero outside disagreements.

Compare the same predictions, order, state partition and feature
with RFC 0332 gradient weights or fixed equal weights. Use one
u64 per group and depth. Keep the existing three features. Require
the posterior to beat both controls and middle as well as pass
RFC 0335 before advancing. No new transmitted fields.

## Decision

Reject this update. It cost one byte against either matched
control and two against middle. No evidence supports more rank.
See the [measurements](../../research/experiments/2026-12-29-memory.md).
