# RFC 0376. Store the newest successor separately

In RFC 0375 widening only the copy lookup saved 122 bytes
on development. Widening only the histogram saved 21. Try
retaining more forecasts inside the micro allocation.

Keep paired replacement. Store the low 28 product bits, the
successor byte, the singleton flag and a validity bit in bits
0–27, 28–35, 36 and 37 of five little-endian bytes. Use the
RFC 0373 scaled set rule. A set has two entries. Use at least
4,096 sets for a 40-bit product with a 28-bit tag. For short
banks use a 24-bit tag and at least 256 sets. On a hit promote
the updated key. On a miss evict the second entry.

Keep 8,192 depth-five histogram entries. Compare 4,096 entries
per short bank and 20,480 separate forecasts with 1,536 per
short bank and 32,768 forecasts. Also test 4,096 per short
bank and 16,384 shared long entries. Verify a separate
32,768-forecast build at 8,192 short entries against copywide
hashes. Exclude this larger control from selection.

Use RFC 0375 panels and limits. Require exact restoration,
at most 319,488 table bytes, at least 95 development bytes
saved over micro, two window wins and no more than 10% extra
pooled decode time. Transfer the smallest qualifying stream.
Require smaller sums on both transfer panels to claim a
size gain. Do not select settings on transfer results.

Decision. Advance farbank to repeated pilot decoding. It
saved 109 development bytes, four across the endpoints and
three across Calgary. See the [report](../../research/experiments/2026-12-30-sharing.md).
