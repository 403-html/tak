# RFC 0295. Decode directly into disjoint file ranges

Even after RFC 0293, the piece queue stores both coded and
decoded copies while appending to the sorted block. Give each
worker a bounded byte range of the original stream and a
separate output descriptor positioned at the piece's final
offset. No temporary piece files. Never trust a stored offset.
Compute input positions from validated lengths and output
positions from the known piece size and index.

Use this only for the split DH01 path. Retain one and two
workers and existing piece order. Require the exact 904,140,379
sorted bytes by digest and full enwik9 cmp. Require total
scratch file lengths below one decimal GB excluding source,
destination, executables and filesystem overhead. Check the
same process budget and both checksums. Compare with RFC 0293.
Preserve the small-input path and test truncated pieces,
worker failures and multiple pieces in the existing suite.

## Procedure

After validating the DH01 and RMG1 headers, let N be the
transformed size. Visit starts 0, 125000000, ... below N.
For each start use size = min(125000000, N − start).
Read the existing unsigned little-endian four-byte length.
Reject zero or values above 2 × size + 8. Require that many
bytes in the source after the length. Pass this position,
length and size to a worker and advance the controller's
source position by length. Reject trailing bytes.

Each worker checks the input interval again, reads exactly
length bytes and performs the existing RMG0 decode. Require
exactly size bytes. Direct standard output to a separately
opened handle on the private sorted file, positioned at start.
Do not use append mode or share the seek position. Wait for
all workers and check file length before inversion. Reject
nonzero exit status. Stop pending workers on error. Keep the
existing inner and outer checksums. No new stream fields.

## Decision

Accept for the opt-in DH01 split path. The full decode needed
904,421,339 temporary bytes, restored every byte and left the
scratch directory empty. See the [measurements](../../research/experiments/2026-12-28-scratch.md).
