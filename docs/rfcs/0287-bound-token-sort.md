# RFC 0287. Full bounded token sort

Freeze RFC 0286 at 256 uses. Scan every byte for vacant
symbols and CRC. Count tokens on the first two million bytes
as a separate sample. Replace maximal matching tokens in a
second pass. Charge the dictionary and nested RMG1 in full.
Require a strict win against 161,628,789 bytes and exact cmp
under a shared decimal GB. Preserve AUTO11 for small inputs.
Report the forced Calgary comparison separately. No search.

## 2. Research decoder

DH01 wraps one [RMG1](0174-predictor-switch.md) stream.
Use unsigned integers and little-endian byte order. No
padding or optional fields occur between the following fields.

| Offset | Bytes | Value |
| ---: | ---: | --- |
| 0 | 4 | ASCII DH01 |
| 4 | 8 | original byte count N |
| 12 | 4 | CRC-32/ISO-HDLC over all restored bytes |
| 16 | 1 | dictionary count K, 1 through 255 |
| 17 | variable | K dictionary entries |
| after dictionary | remaining | complete RMG1 |

An entry consists of a code byte, a one-byte length L from
2 through 48 and L literal ASCII letters or digits. Reject
a repeated code or invalid spelling. Codes may have any byte
value. Entries have no dependency on the encoder's training
algorithm. The dictionary ends no later than byte offset
12767, exclusive.

Require 1 ≤ N ≤ min(caller limit, 1000000000). Decode exactly
one RMG1 stream with its usual MSB-first entropy pieces, one
global sort and original checks. Its decoded size must be
between 1 and N. Reject other inner identifiers, trailing data,
truncation, invalid sort indices, invalid lengths or checksum
errors. Do not retry with another decoder.

For each decoded inner byte, emit its dictionary spelling if
it has one. Otherwise emit the byte. Never expand a spelling
again. Before each write subtract its length from a remaining
count initially N. Reject underflow. Require zero remaining
and the outer CRC after the final byte. The CRC detects
accidental damage. It cannot authenticate input.

Expansion needs the dictionary, fixed I/O buffers and
counters. The inverse sort and entropy workers finish before
expansion. Temporary files can require roughly twice N bytes.
No external model or dictionary. DH01 is a private research
identifier. Old readers reject it. RMG1 decoding stays intact.

## 3. Frozen Rust encoder

Count maximal ASCII alphanumeric runs in the first
min(N, 2000000) bytes. End the last sample run at the sample
boundary. Keep lengths 2 through 48 and counts of at least
256. Sort by descending (length − 1) × count − length − 2,
breaking ties by ascending unsigned byte sequence. Assign
the first 255 eligible words at most, in order, to absent
bytes in ascending order. Stop when no code remains.
Determine absence over the whole file.

On a second pass substitute only entire matching runs. Check
size, original alphabet and CRC again. Reproduce ordinary
RMG1 when no word qualifies. This order of filtering and
assignment is the [backfill trial](0288-backfill.md).

## Decision

Accept DH01 as a research format. The full backfill trial saved
203,517 bytes with exact restoration. Keep AUTO11 for Calgary.
See the [report](../../research/experiments/2026-12-21-collation.md).
