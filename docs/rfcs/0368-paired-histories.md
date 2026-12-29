# RFC 0368. Is the copy predictor missing useful histories?

A direct slot loses its previous suffix on any collision. Pair
adjacent slots into one set and test whether the second most
recent distinct context is worth keeping. Compare two-way sets
in the depth-five bank alone and in all three banks. Use the
original number of entries. Promote on update after a complete
run. No lookup mutation. Keep the eight successors per entry.

In a paired bank clear the low slot bit. Use 17 low product bits
for short tags. The set supplies the other 15. Use 27 low key
bits for the five-symbol bank. Require the RFC 0362 exhaustive
difference test with 15 high product bits and 13 unknown key bits.
Keep four count bits above the tag. A zero count is empty.
Use the same 13-byte entries. Include a diagnostic with a shadow
copy of both layouts at depth five. Count hits unique to each
and common hits before predicting. Ignore empty slots.

Require the diagnostic to reproduce dense streams and both real
arms to restore all inputs. Use RFC 0365 development and transfer
gates with the same limits and panels. Advance only the smallest
eligible real arm. The diagnostic has a separate 851,968-byte
allowance within the same process limit. No public method.

Decision. Stop at development. The best saving was 39 bytes.
See the [report](../../research/experiments/2026-12-29-paired.md).
