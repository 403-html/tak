# RFC 0330. Preserve evidence after a contradictory bit

RFC 0246 shortened the memory of all binary counters and lost.
Test the opposite direction with the RFC 0327 half model. Frequent
contexts may tolerate longer averaging than sparse contexts.
A current contrary bit reduces count c to min(c, 3 + floor(c/2)).
Instead remove ceil(max(0,c-6)/8). Apply to all keys, to the
small-key group only or to the other keys only. Use indices
2, 5, 6, 7, 9, 14 and 15 for the latter as in RFC 0308. Preserve
saturation, shared slots and update order.

Require the RFC 0325 gates versus packed and a size improvement
over half. No additional state or transmitted parameters.

## Decision

Reject. All three variants lost to the unchanged 128-count model.
See the [report](../../research/experiments/2026-12-29-history.md).
