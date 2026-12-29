# RFC 0365. Keep the same source through a repeated run sequence

RFC 0364 found overconfidence when a strong copy and an older
majority disagree. The newest source can change between consecutive
five-run matches. Test whether a preceding correct sequence should
override that change. RFC 0127 tried continuation with four symbols
and RLC1. Here use the dense Dp78 posterior, singleton emission
and all three histogram inputs unchanged. This tests source
selection only. A bigram cannot distinguish these source histories.

Use the existing 65,536-symbol ring, a byte per ring position for
singleton status and a u32 source position per depth-five slot.
After each run prefer the previous source plus one if the predicted
symbol matched. Otherwise start from the newest exact match still
in the ring. Fall back to the original forecast for expired lookups.
Test symbol continuation and a strict arm that also requires matching
singleton status. Allow overlapping repetitions. Expire a replaced
position only after testing the old forecast. Reset at piece start.
Charge 327,680 extra bytes per model. The 125 MB piece cap bounds
all positions. Keep the original posterior and update path in both.

Use RFC 0364 limits and inputs. Compare complete artifacts to dense.
Require at least 95 bytes saved on development, two window wins,
at most 25% extra pooled decode time, exact reconstruction and
smaller sums on both transfer panels before full validation.
Transfer only the smallest qualifying arm. Use private markers.

Decision. Reject. Strict saved 236 development bytes, tied the
endpoint sum and lost one byte on Calgary. See the [report](../../research/experiments/2026-12-29-successor.md).
