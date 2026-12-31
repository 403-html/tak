# RFC 0401. Detect residual bias in recurring run patterns

Two sorted neighborhoods can have the same DB96 probability
but different recent run lengths, symbol identities or error
histories. Can these differences predict the sign of the next
error? Retain the DB96 forecast, including both calibrations.
Apply a third correction using its final probability as input.
Preserve every earlier trajectory. Use the existing integer
cell with 16 fair observations of initial variance. No change
to tensor rank or training.

Allocate 256 cells per decision group for each arm. Select by
the last four completed run length classes (Runs), the front
symbol (Front), or the last eight errors in that group (Errors).
Use the low byte of a per-group decision counter as a matched
control (Cycle). A length class is floor(log2(length)) capped
at three. Shift older classes left by two bits. An error is a
wrong DB96 hard decision with ties favoring zero. Initialize
all histories at zero. Use DR01, DF01, DE01 and DC01.

Compare the RFC 0399 complete panels. Select the smallest
feature arm beating Cycle and DB96 in total and DB96 on two
development windows. Require both transfer sums to beat both
controls, all outputs exact under 1 GB and median time growth
at most 10% against DB96 on each panel before full validation.
Keep any result below the requested 10 MB saving distinct from
the target. No public method or corpus changes.

## Decision

Reject all four under the original rule. Runs beat Cycle by
1,736 bytes but added 300 against DB96. Stop before transfer.
See the [report](../../research/experiments/2026-12-31-structure.md).
