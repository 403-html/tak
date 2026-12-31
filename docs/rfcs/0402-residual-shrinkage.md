# RFC 0402. Shrink sparse run corrections

RFC 0401 showed a large cost for dividing a decision group
into 256 cells. Does delaying the effect of noisy initial
errors preserve a useful run signal? Keep Runs and Cycle
unchanged except for the initial variance of the third
correction. Cross 256 and 4,096 fair observations with each
key. Use Middle and Guard for runs, Phase and Wheel for their
respective rotating controls. Use DM02, DG02, DP02 and DW02.
The rank-two predictor and DB96 correction stay frozen.

Advance only the smaller run arm if it beats DB96 and its
matched rotating control in total and DB96 on two development
windows. Use RFC 0401 transfer, time and safety gates unchanged.
No public method. The objective remains 151,071,045 bytes or
less on complete enwik9.

## Decision

Advance Middle to RFC 0403. It beat Bins and Phase on every
panel. Median decoding time grew by at most 4.5%. Guard
saved less on development. See the
[report](../../research/experiments/2026-12-31-structure.md#3-recent-run-patterns).
