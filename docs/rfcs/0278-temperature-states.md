# RFC 0278. Change confidence outside the expert interval

RFC 0275 limits selection among existing estimates on the
three windows. A persistent local change in the accuracy of
the agreed prediction could justify a probability outside that
interval. A byte bigram does not track the sequence of errors
since a change in run statistics.

Test a two-state matrix product over each decision group.
One state sharpens the final log odds and the other softens
them. Test constant emission spread and a spread derived from
the range of the three stretch values. Use the same emissions
and observations for each matched classical gradient control.
Freeze the original predictor trajectories. Record how often
a coded frequency lies outside the three original estimates.

Use the same exactness, resource and screening rules as RFC
0271. Require at least 0.1% pooled savings over RMG0 and a
strict matched win before attributing value to the matrix
product. Advance the smallest qualifying profile only. No
format or rank changes.

## Decision

Reject all four. The smallest added 733 bytes. It left the
original expert interval on 15.86% of decisions. More range
alone does not improve the predictions in this screen.
See the [report](../../research/experiments/2026-12-21-regime.md).
