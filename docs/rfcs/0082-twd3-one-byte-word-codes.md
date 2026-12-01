# RFC 0082: Give frequent dictionary words one-byte codes

- Status: Rejected at the pooled enwik9 size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: New research wrapper TWD3

## 1. Hypothesis and gate

RFC 0079 substitutes frequent ASCII words and saves 4,818,206
bytes on full enwik9. Its two-byte codes use a common marker.
Assign a distinct single byte to each of the first 12 words
to reduce the transformed input and avoid that shared marker.
Use bytes that cannot appear in valid UTF-8. Escape them if
they occur in the original input. Use the same input, training
prefix, occurrence score, dictionary order, parser and encoder.

Measure physical TWD2 and TWD3 artifacts on the two RFC 0078
8 MiB enwik9 windows, plus held-out Silesia dickens and reymont.
Count all wrapper and payload bytes. Verify all decodes byte
for byte and record wall time and peak process RSS for each
stage. Advance to full enwik9 if the candidate saves at least
0.25% on the pooled windows, saves bytes on at least one
Silesia file against the prior complete-size selection, and
keeps peak RSS below 1 GiB. Keep previous selections on ties
or regressions. Retain the full candidate only if it reduces
the best full size, restores exactly, and meets the memory cap.

## 2. Decoder

Use the RFC 0079 fields, sizes, little-endian order, header
validation, checksums and limits, with magic TWD3. The header
begins with magic at offset 0, original length at offset 4,
CRC-32/ISO-HDLC at offset 12 and entry count at offset 16.
Length-prefixed words start at offset 17. One complete TK32
stream follows the dictionary and ends at physical EOF.
The wrapper has no bit fields. The original size limit is
2^32 - 1 bytes, and the wrapper limit is 8 GiB. Use the same
inner output cap of min(2 times original length, 2^32 - 1).

Define the ordered code bytes as C0, C1, F5, F6, F7, F8, F9,
FA, FB, FC, FD, FE in hexadecimal. These correspond to
dictionary indices 0 through 11. Interpret each transformed
byte in the following order.

1. On FF, read the next byte. Reject if it is absent. On FF
   FF, output a literal FF. On FF followed by an index below
   12, output the corresponding code byte literally.
   Otherwise output the indexed word. Reject an index outside
   the dictionary.
2. On a code byte, output the word at its corresponding
   index. Reject if the word is absent.
3. On any other byte, output that byte.

Reject excess output before writing it. Require that the
final length and CRC match the header. Check the original
output limit before invoking the TK32 decoder. Apply the
existing seekable TK32 decoder and all of its checks. Read
data in 64 KiB chunks and preserve a trailing FF until the
next chunk. No decoder-visible training parameters are added.
TWD2 uses its original syntax and decoder behavior. TWD3
is experimental and has no TAK-C identifier. [RFC 0083](0083-twd3-short-word-selection.md)
extends the permitted word lengths for the short slots.

## 3. Result

The compact tokens save 7,991 bytes (0.178%) on pooled enwik9
windows and 5,221 bytes on Silesia dickens. The reymont
artifact is bigger than both prior candidates. All eight streams
restore exactly. The pooled gate fails. Do not start a full
encode with this dictionary.

[Experiment report](../../research/experiments/2026-12-01-twd3-one-byte-word-codes.md)
