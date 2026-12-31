# RFC 0409. Measure each correction on the same decisions

The RFC 0304 counter in the reconstructed DT04 experiment
records the forecast before three later corrections. Does
run calibration save bytes on most decision families, or
do a few gains hide widespread losses?

Replay the verified RFC 0407 enwik9 stream. Keep separate
histograms of observed frequencies before correction, after
copy correction, after probability bins and at coder input.
Also record the forecast before the rank-two copy mixture.
Sum ideal costs after decoding as in RFC 0304. Require the
same count at all stages per group, every final piece cost
within eight bytes of its actual payload and the complete
sorted SHA-256. Require the recorded physical stream hash.
Check the 1 GB limit. No prediction or format change.

Report losses separately. Use these results to choose a
family for an independent pilot intervention only if its
aggregate final correction costs bytes or one family accounts
for over half the net saving. Do not equate ideal differences
with measured artifact changes. No new corpus.

## Decision

Retain the diagnostic. All eight final estimates were within one
byte of payload size. The first rank decision accounted for 55.7%
of the final correction’s estimated saving. Follow up in RFCs
0410 and 0411.
See the [report](../../research/experiments/2026-12-31-order.md).
