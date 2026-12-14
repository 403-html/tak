# RFC 0201. Replace long orders on binary histories

RFC 0200 reduced size on binary files but left a gap on geo.
Test a different source of redundancy. Contiguous orders five
and six duplicate the match predictor when byte values vary by
field. Keep orders zero to four. Under the RFC 0200 condition,
use the lag byte (h shifted right eight bits AND 255) and
h AND 0xe0e0e0e0 in slots five and six. Retain the two sparse
word substitutions. In binary mode only the first five slots
contribute to contiguous depth. Keep the RFC 0200 gates, including
the recorded transfer checks. They are now regression data.
Reserve /usr/bin/objdump as an additional independent check.

## Decoder and compatibility

Use RFC 0199 decoding, with the substitutions above, under ASCII
LA12 for the direct stream and LW12 for wrapped lines. LEAN12
is the selector option. Keep AUTO9 unchanged except for mapping
PFX1 to LA12 and PWR1 to LW12 when this option is requested.
The condition uses the low four nibbles of the RFC 0163 class
history before each byte. Test for class 6 or 7. Missing nibbles
are class zero. In wrapped mode use the folded bytes for history.

A 33-byte vector consists of hex 61 62 63 00 78 79 7A FF
three times followed by 0A 61 62 63 20 78 79 7A 0A.
The two payloads start with the same 20 bytes.

~~~text
61 61 65 A4 F2 11 FB 14 F8 F8 32 87 CB 83 66 35 50 F6 7F 65
LA12 suffix   92 65 BF DD 82 A1 2C 71 20
LW12 suffix   9A F7 E7 94 B8 F4 38 37 60
~~~

Continue to reject unknown identifiers, excess output, invalid
block sizes, checksum failures and trailing bytes. No public
TAK-C identifier or stable decoder requirement changes.

## Decision

Retain LEAN12 as a speed option. All 18 files beat method 5
on size and both median times. Keep AUTO10 for minimum size.
See [results and limits](../../research/experiments/2026-12-14-lean.md).
