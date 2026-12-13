# RFC 0170. One global suffix neighborhood

## 1. Hypothesis and gate

RFC 0162 reduced enwik9 by over six million bytes by growing the sort
extent from 200 to 500 million bytes. Test one billion bytes while
holding the RSJ3 prediction method and 125 million byte entropy resets
fixed. This permits matching suffixes across the former midpoint.
The cost is more suffix comparisons and a denser inverse index.

Compare with 4a42156. Require smaller complete enwik9 output than bsc
(164,205,798 bytes), unchanged Calgary hashes, independent transfer
round trips, byte comparison for every result and a 1 GiB per-process
virtual limit. Include checksums, lengths and primary indices. No
search. Record failures. This is a maximum-compression research method.

## 2. Decoder

Use RFC 0162 framing with the four ASCII bytes RSJ4. All integers
are unsigned little-endian. The next eight bytes give total size in
0 through 4,294,967,295. Reject a larger size or a size above the
supplied output limit. While bytes remain, take the smaller of one
billion and the remaining count as the original block length n.

Read a four-byte primary index in 1 through n and a four-byte CRC-32
of the original block as in RFC 0162. Fill the sorted column in order.
Each piece restores exactly min(125,000,000, unfilled bytes) bytes.
Read a four-byte coded length in 1 through twice the piece size plus
eight, then that many coded bytes. Reset the RFC 0169 RSJ1 model
before each piece. Reject any failed decode or wrong output size.

Invert the complete column as in RFC 0161. Start at row zero. Visit
exactly n bytes in reverse output order. Reject a visit to the primary
row before the end. At row r read column position r minus one if r is
above the primary index, otherwise r. If this byte is c, advance to
one plus the number of column bytes smaller than c plus the number of
earlier occurrences of c in the column. Require the final row to equal
the primary index. Check the CRC before emitting the block. Reject
short reads, trailing bytes and checksum failures. The empty stream
has only the header. No index or tree travels with the file.

AUTO6 follows AUTO5. Replace RSJ3 with RSJ4 only when the file is
larger than 500,000,000 bytes. Other methods keep their old semantics.

## 3. Resource bounds and alternatives

Sort in ordered batches of up to min(120,000,000, floor((1,050,000,000
minus n) / 4)) positions. The encoder rescans the original input to
populate each batch. Split an oversized two-byte bucket by the third
byte. The end marker sorts before all bytes. Report an encoder error
if a three-byte bucket still exceeds the budget. This is a research
encoder limitation. Repetitive data may also cause slow comparisons.

An unmodified RFC 0161 index would exceed 1 GiB. For larger blocks
build a four-way Huffman tree using all 256 byte frequencies, including
zeros. Store a sequence of two-bit child digits at each internal node
in column order. To read a position and its exclusive rank, follow
its digit and pass the number of previous equal digits as the child
position. At a leaf this gives the exact byte and rank. The tree
changes only the in-memory lookup representation.

A full balanced tree uses four digits per byte. The minimum weighted
path length from four-way Huffman construction cannot exceed that
cost. Use pages with 16 bytes of prefix counts and 48 bytes of digits
if all pages fit in 1,050,000,000 bytes. Otherwise use 320 bytes of
digits per page. At most four billion digits at 1,280 digits per page
and fewer than 85 extra pages for rounding cost less than 1,051,000,000
bytes. Counts and ranks fit u32. Use a separate 1 MiB I/O buffer.
Temporary files and page cache are outside the process limit.

## 4. Validation

Check both page sizes against the smaller inverse, the uniform bound,
heavy pair splitting, invalid cycles, multi-piece and multi-block
streams and the selection threshold. For the transfer test lower the
block sizes to 1 and 2 MiB and the entropy extent to 256 KiB. Use the
new index above 1 MiB. Compare bash and the shared MIME XML database
over one warm-up and five alternating measured rounds.

## 5. Decision

Retain for maximum-compression research. AUTO6 passed M2e with exact
restoration. The scaled transfer pair grew by 494 bytes. Keep the
existing CLI behavior. [Evidence](../../research/experiments/2026-12-13-global-sort.md)
