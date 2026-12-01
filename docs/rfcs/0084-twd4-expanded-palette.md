# RFC 0084: Expand the one-byte dictionary palette

- Status: Rejected at the pooled enwik9 size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: New research wrapper TWD4

RFC 0083 uses 12 one-byte slots. Test 32 slots under the same
training, ranking, dictionary budget, and TK32 profile. The extra
20 values are control bytes that rarely occur in text. Escape every
literal occurrence. Measure the complete streams, since fewer
transformed bytes can still produce larger TK32 payloads.

Compare against the frozen RFC 0083 candidates on two 8 MiB enwik9
windows and held-out Silesia dickens and reymont. Measure wall time,
CPU time and peak process RSS for all stages, and compare every
restoration exactly. Advance to full enwik9 if the two windows total
at least 0.25% less than RFC 0083 and at least one held-out file beats
its previous selected artifact. Require peak process RSS below 1 GiB.
Keep earlier selections on ties or regressions.

## Decoder

Use magic TWD4 at offset 0. All other fields, little-endian order,
header extents, checksums and limits follow RFCs 0079 and 0082.
The ordered palette adds 00 through 08 and 0E through 18 in hex
after the 12 RFC 0082 bytes. It has 32 entries.

Allow words of length 3 through 32 at indices 0 through 31.
Use length 4 through 32 at all other indices. Decode FF FF as
literal FF. Decode FF followed by index 0 through 31 as a literal
palette byte. Decode FF followed by indices 32 through 254 as
dictionary words. A palette byte outside an escape selects its
word. Reject missing words and truncated escapes. Copy all other
bytes. Verify exact declared extent and CRC. Follow the same
bounded TK32 decode and 64 KiB scan as RFC 0082. TWD4 uses a
distinct magic and has no TAK-C identifier.

## Result

The expanded palette saves 8,092 bytes (0.182%) across the two
enwik9 windows and 9,263 bytes on Dickens. Reymont selects
the prior plain stream. All four artifacts restore exactly.
The pooled result misses the 0.25% threshold. End before a
full enwik9 encode.

[Experiment report](../../research/experiments/2026-12-01-twd4-expanded-palette.md)
