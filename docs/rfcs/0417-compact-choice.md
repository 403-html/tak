# RFC 0417. Allocate rank-choice rows on first observation

The RFC 0414 control caught an omitted final pair predictor.
Keep every prediction but ask how much of its dense storage
is necessary. DT04 reserves 65,536 class rows of 66 bytes
before observing any history. Many pairs may never occur
in a short piece. The four-component history and symbol
vectors are used only by the separate ChoiceTensor profile.

Compare native fused DT04 with a paged row store and no
unused ChoiceTensor allocations in the non-tensor path.
Use a u32 directory with zero for unseen. Allocate groups
of 256 rows in insertion order. An unseen read must behave
like a zero row. Allow all 65,536 keys. Keep every update,
rescaling rule, and entropy decision unchanged. Test all
keys, a page transition, cold reads and repeated rescaling.
No new marker or format.

Use RFC 0408 complete panels with the existing input limits.
Require identical artifact hashes, exact bytes and a 1 GB
process limit. Compare both directions with one warm-up
and five alternating measured passes. Require at least 5%
lower median panel peak RSS for both operations and at most
5% growth in median wall time per direction on development.
Require lower median peaks and the same time gate on both
transfer panels. Reject on any failure. A passing result
applies only to pilots until full validation.

## Decision

Reject. Endpoint decoder time grew 8.59% despite lower resident
memory.
See the [report](../../research/experiments/2026-12-31-quartets.md).
