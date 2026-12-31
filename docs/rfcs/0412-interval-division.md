# RFC 0412. Reuse the rank model's reciprocal table

RFC 0409 places most final cost on rank splits. Each split
also computes twenty integer quotients. Can the reciprocal
table used for pair rates replace eighteen of those divisions
without changing a single prediction?

Use the DT04 research build with capped short histories.
For left count a and remaining total t, use n = 4096a + 2048
and d = t + 1. In slots 0 through 6, 8 through 10 and 12
through 19, t is at most 32768. Reuse rates[t] equal to
ceil(2^48 / d). Compute floor(n × rates[t] / 2^48). Since
a ≤ t, n < 4096d and nd < 2^48. The upward error before
truncation is less than 1/d. The product is below 2^61.
Keep exact division for slots 7 and 11. No new table,
stream change or model state.

Compare native fused DT04 and reciprocal decoders on RFC
0404 development streams. Verify original hashes and exact
restoration. Use one warm-up then five alternating measured
passes. Require at least 2% shorter median pooled decode time
and four paired wins. Only then repeat on both transfer
panels. Require lower medians there and no increase in peak
RSS above 5%. Keep 1 GB per process. Reject on any mismatch.
A pilot improvement needs full confirmation before adoption.

## Decision

Reject. Scale won three pairs and its median was slightly slower.
All outputs matched.
See the [report](../../research/experiments/2026-12-31-order.md).
