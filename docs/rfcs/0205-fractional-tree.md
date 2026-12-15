# RFC 0205. Use a fractional tree budget

The reduced 0204 model beat every comparator but exceeded the
32 MiB RSS gate by 1,112 KiB on encode. Halving the tree count
again risks too many evictions. Use the existing AUTO10 multiply
and shift index to remove one eighth of the maximum tree storage,
saving 3,276,800 bytes. Keep the 0204 compact calibration. Compare
with the same indexing at 2^20 trees to measure the mapping effect.
Reapply the RFC 0204 gates and require at most 0.25% growth over
its compact arm. Do not select a cap per file.

## Decoding and compatibility

FAST12 selects LEAN12 then replaces LA12 with FC12 and LW12
with FW12. FAST12 is an encoder option. The four-byte ASCII
method identifiers apply only to research artifacts. Use the
RFC 0201 envelope and reconstruction, including the 1 MiB block
limit, CRC, line restoration and rejection rules. Keep the RFC
0201 predictor and mixer updates. Reset all state per block.

For a block of n bytes, round 8n up to a power of two and clamp
to [32768,917504] trees. Map a 32-bit hash to the upper 32 bits
of its unsigned 64-bit product with the tree count. Keep the
original tag and four-entry replacement group. The count is
always divisible by four. This change only affects FAST12.

Use the RFC 0176 interpolator with three rows per bit. Let P
be the partial byte including the leading one, f the previous
byte, pair the last two bytes with f in the low byte, and r
the low five previous prediction error bits. Missing history
is zero. Use these row indices in a 24576 by 32 table.

    (241 P + f) mod 8192
    8192 + ((241 pair + P) mod 8192)
    16384 + 256 r + P

Initialize, split and interpolate as in RFC 0176. Let U sum
the three interpolated frequencies. Code with (4q + 4U + 8)
shifted right four and clamped to 1 through 4095. For each of
the six used entries x add floor((target − x)/64). Target
is zero for one and 16777280 for zero. Shift r left one and
append one iff the prediction was wrong. Predict one iff the
original q is below 2048. Use original q for mixer updates.
Calibration applies to the folded input before separator recovery.

For the 33-byte RFC 0201 test input the payloads start with

~~~text
61 61 BD 56 3D 2D 5B EC 43 EE 26 66 B8 BB 71 48 49 CD 4D C0
~~~

Append BF DF 34 81 55 5F 30 ED for FC12 or D8 90 6F F3 81 A6 C5
5F 80 for FW12. Only the private research runner recognizes these
new identifiers. Older payloads keep their existing interpretation.

## Decision

Retain FAST12 for bounded-memory small-file experiments.
The [measurements](../../research/experiments/2026-12-15-calibration.md)
meet the aggregate timing and memory gates and all 126 size checks.
Keep AUTO10 as the size leader. Do not assign a public codec ID.
