# RFC 0085: Join a following space to one-byte word codes

- Status: Rejected at the pooled enwik9 size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: New research wrapper TWD5

## Hypothesis and gate

RFC 0084 gives 32 words one-byte codes. Test 32 one-byte entries
that each include one trailing ASCII space. Rank their observed
occurrences times entry length minus one. For the other slots,
rank ordinary words by the original two-byte score after
subtracting occurrences represented by the selected spaced entries.
Keep bytewise lexical ties, the 8 MiB training prefix, 64 KiB
boundaries, dictionary budget, and wide-chain TK32 encoder.

Compare complete streams on the same two 8 MiB enwik9 windows and
the two held-out Silesia files. Advance to full enwik9 only if the
pooled result saves at least 0.25% over the frozen RFC 0083 TWD3
control, improves over TWD4 in aggregate, and at least one held-out
file beats its previous selected size. Verify exact restoration
and require peak process RSS below 1 GiB. Keep previous selections
on ties or individual regressions.

## Decoder

Use magic TWD5. The header, bit and byte ordering, fields and
physical EOF rules follow RFC 0079. Use the fixed palette,
token order and escaping from RFC 0084.

The first 32 entries require 3 through 31 ASCII letters and
one trailing ASCII space, for an exact length of 4 through
32 bytes. When fewer entries exist, every present short entry
must follow this rule. The other entries require 4 through
32 ASCII letters. Reject duplicate entries, invalid characters,
invalid lengths and invalid token indices. Restore each decoded
dictionary entry exactly, including its space. Check original
limits and both integrity checks. TWD5 is experimental and
has no TAK-C identifier.

## Result

The spaced entries add 12,500 bytes over TWD3 and 20,592
over TWD4 on pooled enwik9 windows. Both held-out candidates
are larger than the previous selected files. All four
restorations pass. End the experiment before full enwik9.

[Experiment report](../../research/experiments/2026-12-01-twd5-spaced-word-codes.md)
