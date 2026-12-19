# RFC 0260. Word boundaries in folded text

NPROSE misses lrzip with ZPAQ on plrabn12.txt by 545 bytes.
After folding lines, a word hash alone cannot tell a fresh
sentence from the middle of a phrase. Compare CW10 with two
extra contexts. Keep the final byte with the preceding word
and test the previous two words together with the current one.
Also test replacing the older-word key and sixth-order key
instead of adding inputs. Compare FW12 as an existing decoder
alternative. Screen plrabn12.txt first. Require less than
126,097 bytes and exact decoding. Select the least expensive
successful context count before checking all folded inputs.
Require smaller totals on both corpora and all 29 files below
lrzip. Preserve the Calgary max6 wins. Keep the 1 GB limit,
1.25 times xz guard and no trial encodes. Reserve the previous
transfer panels for regression tests and new prose for transfer.
No public format change.

## Decision

Reject both key changes. For the [RFC 0256](0256-short-row-cache.md)
text keys append u XOR f and w XOR R(u,11) XOR R(v,21) in add.
Append two zero keys in binary mode. Keep both purity and odds
for every key. Move the last four mixer inputs after them. In
swap replace the last two text keys instead. Both pilots reused
temporary CW10 labels with matching decoders. Do not retain those
streams. FW12 wins on size but uses more predictors. See the
[measurements](../../research/experiments/2026-12-19-retention.md).
