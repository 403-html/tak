# RFC 0089: Test 96 adaptive dictionary slots

- Status: Rejected at the pooled enwik9 size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: New research wrapper TWD7

RFC 0087 found a gain from 64 one-byte codes. Test 96 codes
before increasing the palette again. Additional codes shorten
more words but leave fewer literal byte values unescaped.
Use the same 8 MiB prefix, frequency rules, fixed 32-byte
prefix of the palette, word costs, 255-entry dictionary, and
wide-chain TK32 encoder. Select 64 extra values under the
RFC 0087 exclusions and bytewise tie rule.

Use the RFC 0088 inputs and frozen TWD6 prefix controls.
Charge all metadata. Require at least 0.10% pooled savings on
the two 16 MiB enwik9 windows, a gain on at least one held-out
Silesia input, exact restoration, and less than 1 GiB peak
process RSS. Compare times and memory by stage. Keep earlier
profiles on per-file ties and regressions. Run full enwik9 only
if the candidate passes this screen.

## Decoder

Use magic TWD7 at offset zero. Use the original length and CRC
fields, word count, little-endian order, header bounds, inner
TK32 stream and physical EOF rules from RFCs 0079 and 0087.
The first 96 dictionary entries allow 3 to 32 ASCII letters.
The remaining entries allow 4 to 32.

After the last word read exactly 64 additional palette bytes.
Append them to the fixed 32-byte palette. Apply the RFC 0087
eligibility and uniqueness rules to the extension. Reject
truncation, duplicates and reserved values. Decode bare palette
bytes as their indexed words. Decode FF 00 through FF 5F as
literal palette bytes, FF 60 through FF FE as dictionary words,
and FF FF as literal FF. Copy other bytes. Reject missing words,
invalid tokens, bad checksums, and wrong output extent. Use the
existing seekable TK32 decoder and all original limits. TWD7 is
experimental and has no TAK-C identifier.

## Result

TWD7 saves 6,294 bytes (0.072%) on pooled enwik9 windows,
2,292 on Dickens, and 45,744 on Samba. Every stream restores
exactly. The pooled result misses its gate. End this arm before
full enwik9. RFC 0090 tests the wider palette with distributed
training.

[Experiment report](../../research/experiments/2026-12-01-twd7-adaptive-palette-96.md)
