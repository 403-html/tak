# RFC 0399. Separate rank and length calibration

Does either decision family explain nearly all DB96 gains?
Keep the rank-two predictor and the original DS93 correction.
Apply DB96's second correction only to groups 0 through 15
(Rank), or only to groups 16 through 31 (Length). Allocate
the same 512 cells in each private build. Use DR99 and DL99.
Use DS93 and DB96 as the uncorrected and joint controls.

Repeat the RFC 0396 complete panels with a 1 GB limit, one
worker and exact recovery. Verify all control hashes. Require
each component to beat DS93 on all three sums before treating
it as useful. Consider removing a component for speed only
if the remaining one retains at least 95% of DB96 savings on
every panel. This attribution test cannot select a full record.

## Decision

Keep both corrections. The larger isolated saving on each panel
retained at most 61% of the joint saving. See the
[report](../../research/experiments/2026-12-31-structure.md).
