# RFC 0293. Reuse sorted storage for inverse fragments

Once the rank index is built it owns all information from the
sorted bytes. Overwrite that private temporary file with the
RFC 0292 fragments. Write a bounded list of byte ranges in
logical order. Expand directly from those ranges with both
checksums. Do not write a separate joined block or expanded
temporary file. Preserve the compressed file and all caller
inputs. Retain the serial decoder and original split control.

Use the full DH01 artifact at c2fa82e. Measure peak temporary
file lengths separately from destination and process RSS.
Require less than half the previous 3N peak, where N is the
transformed length. Require exact full cmp and existing
Calgary and enwik9 checks. Reject any checksum bypass or
budget violation. Screen elapsed time against RFC 0292.
Report single observations separately from repeated runs.

## Decoder and failure handling

The inverse-consume command destroys its input. Pass only a
private disposable sorted block. Open the work file for reading
and writing without truncation. Clone its handle. Complete the
index read before rewinding and writing through the clone.
Never pass the caller's archive to this operation.

Apply the same traversal, join and rejection checks as RFC 0292.
Instead of copying each forward chunk into a second block, collect
its file offset and length. Write the list in reverse collection
order. Chunk contents already have forward byte order. The serial
fallback writes the inverse directly over the consumed work file
and records a single range covering all N bytes.

The list is private scratch data. It has no stream identifier.
It consists of consecutive eight-byte entries, each an unsigned
little-endian offset at byte zero and an unsigned little-endian
length at byte four. Start at offset zero in the list. Require
one through floor(N/32768) + floor(N/65536) + 1 entries. Require
a work file of exactly N bytes, 1 ≤ N ≤ 1,000,000,000. For each
entry require nonzero length, offset plus length at most N in
64-bit arithmetic and length at most the unconsumed byte count.
Seek and read each range exactly. At N bytes require list EOF.
The writer partitions the file. The reader checks the inner CRC
over the logical sequence and the DH01 size and CRC over expanded
bytes. Reject malformed or incomplete lists and I/O errors.
These checksums do not authenticate the stream.

The driver opens a fresh destination exclusively. It removes that
output if the expansion process fails. Data can be visible before
validation. A crash can leave a partial output. Treat the result
as valid only after successful exit. The private command does not
replace the existing read-only inverse API.

## Decision

Accept recycling. It restored every byte and cut the integrated
inverse scratch requirement to 904,421,339 bytes. The old entropy
queue still peaked above a decimal GB. Use [RFC 0295](0295-direct-pieces.md)
for that phase. See the [measurements](../../research/experiments/2026-12-28-scratch.md).
