# RFC 0197. Compare packed suffixes without expanding bytes

RFC 0196 increases suffix comparison cost. Eight seven-bit symbols
in big-endian order have the same ordering as their expanded bytes.
Compare them directly unless either region touches an escaped group.
During bucket scans skip words whose eight starting bytes are all
outside the active first-byte interval. Require identical positions
and transformed bytes. Measure both changes against RFC 0196 on
its four inputs. Before choosing a faster scan, also force small
batches to exercise the skip logic. Use the same decimal process
cap. Require lower median sort time on both nested prefixes before
replacing the initial packed comparator. Validate the selected
variant on all enwik9. No change to the format or decoder.

## Allocation and order

Use the packed path for a sort above 900,000,000 bytes. Reserve
959,000,000 bytes for input and order records. Store eight bytes
below 127 as a big-endian sequence of eight seven-bit values.
Otherwise store FF 00 00 and a big-endian u32 index into an array
of literal groups. Pad the final group with zeros. Bound the array
to leave room for six million eight-byte positions. Reclaim unused
capacity before choosing the batch size, at most 40 million.

Partition by byte pair. The missing second byte precedes zero.
Split oversized pairs on bytes three and four. Reject a group
that still exceeds the batch. Within a pair sort on bytes three
through six padded with zeros, then on the remaining suffix.
Break padded ties by length. Keep one-based primary indexing.
An escaped group in either comparison requires ordinary byte order.

Use the same work limit for uncompressed input plus positions and
for the inverse page arrays. Reject an oversized inverse index
before allocating its pages. A uniform billion-byte input cannot
fit even the low-overhead inverse index. This experimental tool
can refuse previous large inputs on resource grounds. It never
interprets them differently. Use disk for scratch on large jobs.

## Decision

Retain for inputs above 900 MB. The packed path checks the
inverse index budget before output. Sum pair counts by first
byte to obtain the original histogram. The transform preserves
these counts. Both full stages passed under the cap. See the
[report](../../research/experiments/2026-12-14-lean.md) for
single-run limits and the separate histogram check.
