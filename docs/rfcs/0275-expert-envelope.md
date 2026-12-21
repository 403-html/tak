# RFC 0275. Measure the room left for expert selection

Does a more elaborate selector between the same experts have
enough headroom to close the observed relative gap to max6?
Keep the RMG0 expert trajectories fixed. Sum ideal bit costs
for the actual mixture, the better of pair and specialist and
the best of plain, general and specialist after seeing each bit.
The last two are clairvoyant diagnostics. They ignore selection
cost and cannot encode files. A convex combination cannot
assign more mass to an outcome than the best component.

Measure the three s windows separately. Confirm unmodified
payload hashes and exact recovery. Stop work on selector-only
variants on these windows if even the three-way bound falls
short of the full-file relative gap. Do not extrapolate to
enwik9. Keep the 1 GB process limit.

## Decision

The best individual expert after each outcome could save only
6.0143% of ideal cost here. Stop selector-only tuning. Measure
the envelope on the full artifact in RFC 0277.
See the [report](../../research/experiments/2026-12-21-regime.md).
