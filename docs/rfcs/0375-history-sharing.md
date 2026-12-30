# RFC 0375. Which consumer needs the long history?

The micro and index layouts differ by 133 development bytes.
Both widen the five-symbol histogram and the newest successor
used by the rank-two chain together. Is most of that saving
from the newest successor?

Keep the two short banks at 8,192 entries. Maintain both 8,192
and 32,768 entries for depth five on all arms. Use RFC 0372
product indexing. Independently select the bank for the histogram
and for the newest symbol and singleton forecast. Keep the chain,
weights and arithmetic unchanged. Charge all 57,344 entries.
Use the same private identifiers on the two unchanged predictions.

Run the four combinations on the three development windows,
both endpoints and 18 Calgary members under RFC 0371 limits.
Require exact restoration, identical micro hashes and identical
available index hashes. Count all stream bytes and compare
marginal savings at both capacities. If one consumer saves at
least twice as many development bytes as the other at both
settings, investigate giving that consumer more space. Keep
transfer separate. This diagnostic cannot promote a stream.

Decision. Investigate separate storage. Widening the copy
lookup saved 112–122 development bytes and did not shrink
either transfer sum. See the [report](../../research/experiments/2026-12-30-sharing.md).
