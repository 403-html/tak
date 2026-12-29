# RFC 0371. Allocate history by depth

Can shorter histories release enough slots to enlarge the copy
bank within the paired budget? Cross 8 or 16 Ki entries for each
short bank with 32 or 64 Ki entries for depth five. Compare to
32/32/32 paired. Keep two entries per set. Take high product
bits as in RFC 0369. Keep 20 low product bits on short keys
because the smallest set index uses 12 bits. The existing
28-bit depth-five tag proof holds for both capacities.

Use the RFC 0369 one-worker 1 GB pilot and complete streams.
Require all runs to restore exactly. For a memory option require
at least 25% fewer entries than paired, at most 0.02% more bytes
and at most 10% more pooled decode time on development. Transfer
the smallest allocation passing those gates, breaking ties by
size. Apply the same size and time gates to both transfer panels.
For an equal-budget size option require two window wins and 95
bytes saved over paired before transfer. Do not select on transfer.
Use private markers and no encoder search.

Decision. Narrow halved the allocation with one additional development byte. Neither 64 Ki copy bank met the size threshold.
See the [report](../../research/experiments/2026-12-29-allocation.md).
