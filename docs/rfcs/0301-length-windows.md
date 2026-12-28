# RFC 0301. Track recent continuations of a sorted run

The successor label in RFC 0300 did little for symbol prediction.
Can recent continuation outcomes predict a run's own length?
The rank interval inputs are zero during length coding. Reuse those
slots. Compare per-symbol histories, symbol plus geometry histories,
and both plus global histories. Keep rank coding and all other model
updates unchanged. Use the same control and gates as RFC 0300.

## Procedure

Index three bit histories by the existing length decision tag, then by
no further key, the current symbol, or the current symbol and geometry.
At each key use the last 4, 16 and 64 outcomes, capped by the available
history. For z zero bits in n trials use half the existing log odds
at floor((4096 z + 2048)/(n + 1)). Put the three sets in positions
20 through 28 starting at zero. Zero disabled sets. Append the actual
bit to all histories only after coding. Keep the same allocation in
each ablation. The control has no extra histories.

## Decision

Reject. Pooled histories saved 59 bytes. Each narrower arm saved less.
See the [screen and patches](../../research/experiments/2026-12-28-successors.md).
