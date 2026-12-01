# RFC 0087: Extend TWD4 with rarely used byte codes

- Status: Retained for maximum-compression research selection
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: New research wrapper TWD6

## Hypothesis and gate

RFC 0084 adds 20 one-byte slots and saves 8,092 bytes on the
two enwik9 windows. Add 32 further slots with low literal
escape cost. Preserve TWD4's fixed byte prefix. Count literal
bytes in the same 8 MiB dictionary training prefix. Append
the 32 least frequent eligible values, with ties by byte value.
Exclude the fixed palette, FF, ASCII letters, ASCII space,
and ASCII whitespace bytes 09 through 0D. Use the same word
scores, 255-entry budget, and wide-chain TK32 encoder.

Charge all bytes, including the additional palette metadata.
Use the RFC 0084 inputs and frozen TWD3 and TWD4 artifacts as
controls. Advance if pooled windows save at least 0.25% over
TWD3 and improve over TWD4, and at least one held-out input
improves over its previous selection. Require exact restoration
and peak process RSS below 1 GiB. If the screen passes, run
full enwik9 and retain TWD6 only if it improves the verified size.

## Decoder

Use magic TWD6. Use the little-endian fields, word extents,
buffering limits and integrity checks from RFCs 0079 and 0082.
For the first 64 entries allow ASCII words of length 3 through
32. All remaining entries require length 4 through 32.

After the last word, read exactly 32 bytes and append them
to the fixed RFC 0084 palette. Reject truncation, duplicate or
ineligible values, and invalid inner streams. The embedded
TK32 stream immediately follows and ends at physical EOF.
Interpret the 64 palette bytes and FF escapes as in RFC 0084
with 64 in place of 32. In particular, FF 00 through FF 3F
emit literal palette bytes and FF 40 through FF FE emit
dictionary entries. FF FF emits a literal FF. A bare palette
byte whose index has no word is invalid. Reject any invalid
token, extent, or integrity check. No encoder counts are
required by the decoder. TWD6 has no TAK-C identifier.

## Result

TWD6 saves 14,261 bytes (0.320%) on the pooled enwik9 windows
versus TWD3 and 6,169 bytes versus TWD4. Dickens saves 15,919
bytes against its previous selection. Reymont keeps the prior
plain stream. All four artifacts restore exactly. Advance to
a full enwik9 encode.

## Full enwik9 verification

The candidate produces a 230,058,862-byte artifact and saves 981,749 complete bytes (0.425%)
against RFC 0083. All 1,000,000,000 bytes restore exactly.
Peak process RSS is below 1 GiB for each stage.
Retain the TWD6 candidate for maximum-compression research selection.

[Experiment report](../../research/experiments/2026-12-01-twd6-adaptive-palette.md)
