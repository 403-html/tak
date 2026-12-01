# RFC 0093: Test 128 adaptive dictionary slots

- Status: Rejected at the pooled enwik9 size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: New research wrapper TWD8

RFC 0091 verified a palette of 96 one-byte codes on full
enwik9. Test 128 under the same 16 MiB training budget.
More words receive one-byte codes. The larger palette also
escapes more literal bytes and adds 32 bytes to the header.
The test measures whether the net effect survives TK32.

Use the RFC 0091 counting, ranking, block boundaries,
dictionary limit and TK32 settings. Choose 96 adaptive
values under the RFC 0087 exclusions and tie rule. Compare
complete artifacts against RFC 0091 on the two frozen enwik9
windows and the two independent Silesia files. Advance to
full enwik9 if the pooled windows save at least 0.10% and
at least one held-out file improves. Require exact restoration,
peak process RSS under 1 GiB and full-artifact accounting.

## Decoder

Use magic TWD8 at offset zero. Use the original length and
CRC fields, word count, little-endian order, header bounds,
inner TK32 stream and physical EOF rules from RFCs 0079 and
0087. The first 128 dictionary entries allow 3 to 32 ASCII
letters. The remaining entries allow 4 to 32.

After the last word read exactly 96 additional palette bytes
and append them to the fixed 32-byte palette. Apply the RFC
0087 eligibility and uniqueness rules. Reject short reads,
duplicates and reserved values. Decode bare palette bytes
as their indexed words. Decode FF 00 through FF 7F as literal
palette bytes, FF 80 through FF FE as dictionary words and
FF FF as literal FF. Copy other bytes. Reject missing words,
invalid tokens, bad checksums and wrong output extent. Use
the existing seekable TK32 decoder and all original limits.
TWD8 is experimental and has no TAK-C identifier.

## Result

The candidate adds 1,780 complete bytes on pooled enwik9
windows. It saves 2,857 bytes on Dickens and 49,936 on
Samba. All four artifacts restore exactly and meet the
memory limit. End this arm before full enwik9.

[Experiment report](../../research/experiments/2026-12-01-twd8-adaptive-palette-128.md)
