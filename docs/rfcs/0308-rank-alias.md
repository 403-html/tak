# RFC 0308. Separate rank evidence from hash collisions

The 18 count predictors share one million slots. In particular,
high-cardinality histories can overwrite small geometry contexts.
Compare DH01 with four times as many slots and with the original
capacity partitioned into two equal banks for high and low cardinality.
Also test exact keys in a direct-mapped cache at the original slot
count. A mismatch predicts the original cold prior and resets on
update. This distinguishes stale collisions from useful pooling.

Use the three complete 2 MB enwik9 development streams of RFC 0306.
Require at least 0.1% pooled savings and two wins. Only advance the
smallest passing arm to both endpoints and Calgary. Require both
endpoints and the Calgary sum to shrink, no file above 1.25 times
control, pooled decode time below 1.25 times control and exact bytes
within a decimal GB per process. No wire assignment or encoder search.

## Decision

Reject. Wide saved 33 bytes and split banks saved four.
Exact owners cost another 35 bytes over the parent. Partition keys
2, 5, 6, 7, 9, 14 and 15 into the upper half, numbering from zero.
Use the high 19 hash bits inside each half. Use the high 22 hash bits
for wide. See the [report](../../research/experiments/2026-12-28-density.md).
