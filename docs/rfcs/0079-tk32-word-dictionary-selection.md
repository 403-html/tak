# RFC 0079: Select complete TK32 word dictionary artifacts

- Status: Retained for maximum-compression research selection
- Date: 2026-11-30
- Scope: Maximum-compression research selection
- Format change: New research wrapper TWD2

RFC 0078 saved 92,098 complete bytes across two enwik9
windows, but added 174 bytes on reymont. A fixed choice
can regress a file. Measure the plain and wrapped streams
and keep the smaller complete artifact. Keep plain TK32 on
a tie. This research selection uses two encode trials.
It does not change the general-purpose profile.

Use the RFC 0078 word boundary, score, order, and coding.
Limit training to the first 8 MiB. Add an original CRC to
the wrapper. Start full enwik9 after the two preliminary
windows meet the 0.5% pooled size gate. Check transfer on
the independent Silesia dickens file and rerun reymont
with the final wrapper. Charge every byte and verify
every decode. Require peak process RSS below 1 GiB.
The full target is 235,828,939 bytes or smaller.

## Decoder

A wrapper consists of the following byte fields and ends
at physical EOF. Integers use unsigned little-endian
encoding. No wrapper bit fields are present.

| Byte offset | Bytes | Meaning |
|---:|---:|---|
| 0 | 4 | ASCII magic TWD2 |
| 4 | 8 | Original byte count, at most 2^32 - 1 |
| 12 | 4 | CRC-32/ISO-HDLC of the original bytes |
| 16 | 1 | Number of dictionary entries, 0 through 255 |
| 17 | Variable | Dictionary entries in index order |
| After dictionary | Remaining | One complete TK32 stream |

Each entry begins with a one-byte length from 4 to 32,
followed by that many ASCII letters. Each word is unique.
Reject duplicate words, invalid entry bytes, truncation,
and any unsupported magic. Reject wrappers above 8 GiB or
an original length greater than the caller's output limit.
The caller's limit is at most 2^32 - 1 bytes.

Decode the inner TK32 stream using an output limit equal
to the lesser of twice the declared length and 2^32 - 1.
Apply all TK32 rejection and checksum rules. Scan its output
in order. Copy a byte other than FF. On FF, consume the next
byte. If that byte is FF, output a single FF. Otherwise
output the indexed dictionary word. Reject an out-of-range
index or a missing byte after FF. Reject excess output,
a final length mismatch, or an original CRC mismatch.

The reference runner uses a 64 KiB input buffer and a
bounded expansion buffer. The original runner spools the inner
artifact to a temporary file. [RFC 0080](0080-twd2-seekable-payload.md)
decodes the embedded TK32 stream in place.
The wrapper is experimental and has no TAK-C identifier.

## Result

The selector keeps plain TK32 on reymont and saves
72,216 complete bytes on independent dickens. The full
enwik9 wrapper contains 232,193,874 bytes and restores
all 1,000,000,000 bytes exactly. It is 3,135,065 bytes below
Zstandard -19. Both full TAK stages stay below 1 GiB
of peak process RSS.

[Experiment report](../../research/experiments/2026-11-30-tk32-word-dictionary.md)
