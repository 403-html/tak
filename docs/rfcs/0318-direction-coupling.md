# RFC 0318. Couple the orientations of two neighboring symbols

## Hypothesis

Given a candidate interval I, the two most recent distinct run
symbols f and o may agree on whether members of I tend to precede
or follow them. A bigram has no o. RFC 0310 coupled horizons.
Here couple edge directions after pooling horizons. In particular,
two equally strong pooled predictions may point in opposite directions.

## Test

Retain the RFC 0316 mixed feature and all updates. For each source,
sum its two normalized forward rates over horizons to get F and
likewise get B for reverse. Include one unit per rate. Append one
half-log-odds feature comparing the left and right intervals.
Compute each interval score using the same four inputs.

- Parallel uses F(f) F(o) + B(f) B(o).
- Cross uses F(f) B(o) + B(f) F(o).
- Independent uses (F(f) + B(f)) (F(o) + B(o)) / 2 rounded down.

The first two are rank at most two over the two sources for fixed
interval and history tables. Independent is rank one. The existing
adaptive additive model provides a no-product control. Use u64.
Each factor is at most 131072, so multiplying the score by 4096
fits. No floating point, side data, lookup history or rank increase.

Apply the same RFC 0314 gates. Credit orientation only if the
winning product arm also beats independent and mixed. Require
the same ordering on transfer before claiming an advantage.
This is a private probe with no wire allocation.

## Decision

Reject. Parallel beat independent by eight bytes but lost 369 to mixed.
See the [report](../../research/experiments/2026-12-28-priors.md).
