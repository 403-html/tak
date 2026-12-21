# RFC 0272. Separate recent counts from longer trends

RMG0 feeds nested windows to a fixed-step gradient. If all
windows have the same log odds, one update moves several
nearly identical coefficients. Separate the common trend from
changes of scale. Test adjacent differences and a balanced
Haar transform on the eight frequency and four pair inputs.
Keep all other inputs and predictor settings fixed. Use the
unmodified RFC 0174 switch. Include a control that halves
those twelve inputs without changing axes.

Use the RFC 0271 data, accounting, limits and exactness checks.
Require at least 0.1% fewer pooled bytes than RMG0. Require
the transform to beat the scale control before transfer. Use
the smallest eligible total for transfer. Reject regression on
pooled w1, w5 and w9 or on z1. No new decoder ID for pilots.

## Decision

Reject. Haar beat the half-scale control but added 1,477 bytes
over RMG0.
See the [report](../../research/experiments/2026-12-21-regime.md).
