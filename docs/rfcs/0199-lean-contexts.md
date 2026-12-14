# RFC 0199. Reduce work per bit in the compact profile

## Design

RFC 0198 changes capacity but still reads and updates 20 context
trees per bit. In particular a separate match predictor already
follows long byte strings. Test keeping contiguous orders zero
through six, both class histories, the current word, its combination
with the preceding word and the class/pair combination. Drop the
two longest orders, the three sparse byte masks, the lag byte,
the prior-byte word combination and the oldest word combination.
Use 12 trees, 27 features and a depth of at most seven. Renumber
the retained keys in their original order. Keep the RFC 0198 cap.

## Gate

Compare with both earlier controls. Use the RFC 0198 timing,
transfer and integrity rules. Require at least 15% lower median
encode and decode times than method 5, lower peak RSS both ways
and fewer complete bytes than both method 5 and the recorded
714,518-byte max6 result on Calgary. Allow a 5% size cost over
AUTO9 in exchange for speed. No extra search. Reject any mismatch.
Keep separate private identifiers for changed predictions.
This test cannot advance a two-corpus size checkpoint by itself.

## Decoding

Use the RFC 0163 PFX1 envelope and operations for LCT1. Use the
RFC 0180 PWR1 wrap and restoration steps for LCW1. Change only
the prefix model in each case. In zero-based PFX1 key order take
0 through 6, 12 through 15, and 19. Use indices 0 through 11 in
the hash salts. Set depth to the greatest seen order index plus
one among indices 0 through 6, or zero when none are seen.
Use 27 weights per row with the two match features last.
Cap the tree count at 2^21. Keep the existing 1 MiB block limit.
LEAN applies the AUTO9 selector and substitutes these two methods
for PFX1 and PWR1 respectively. LEAN is an encoder option only.
These identifiers are private to the research runner.

## Decision

Pass on totals. Superseded before publication by RFC 0201.
LCT1 and LCW1 remain prototype labels only. The runner implements
only the final variant to avoid maintaining duplicate decoders.
