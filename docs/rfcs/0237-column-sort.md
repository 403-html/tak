# RFC 0237. Sort grouped columns

The subtraction screen on kennedy.xls saved more than transposition.
On pic the same subtraction increased size while transposition helped.
Test one permutation for both instead of adding two decoders. Use
the RFC 0234 best lag from 8 through 512. Save the stride in two
bytes. Reject transposition without a legal stride. Use TBR1 after
the permutation. No trial encodes. For unmatched inputs with at
least 1/8 zero bytes in the first 64 KiB, use FC12 below 64 KiB
and TCF9 otherwise. The small direct fallback limits the expense
of bit prediction. Use TBR1 elsewhere. Preserve RFC 0235 gates.
Compare NSORT, this NCOL policy and xz -9 -T1. The transfer data
remain unseen. No stable identifier.

## Private decoder delta

Extend the [native reader](0233-native-small.md) with the existing
[TBR1](0101-adaptive-bwt-runs.md) and [TCF9](0119-contextual-frequency-calibration.md)
methods plus ASCII BC01. Use unsigned little-endian integers and
the same output cap and CRC. Reject unknown magic. An empty file
ends at byte 12 and cannot use BC01. For these three methods read
the four-byte field at offset 16 as primary row P in 1 through
original length N. Reject other values. Direct profiles still
require marker 1. BC01 alone inserts a two-byte stride D at offset
28 in 8 through min(512,N). Payload starts at offset 30 there,
28 otherwise. Coded length excludes D. Reject any missing or
trailing bytes. Limit input to twice 1 MiB plus 38 bytes.

Decode exactly N transformed bytes with the identified payload
model, using TBR1 for BC01. For each transformed byte in order,
pair it with its zero-based position i plus one if i >= P,
otherwise with i. Stable sort pairs by unsigned byte. Start
row at P. For each of N output positions reject row zero, then
emit the byte at pair index row minus one and replace row with
its paired position. Require final row zero. Store the position
in the high 24 bits of a u32 and the byte in the low eight bits.

For BC01 scatter the resulting bytes into the original positions
in this order. A partial last row needs no padding.

```text
for column = 0 .. D-1 inclusive
    for i = column while i < N step D
        output[i] = next byte
```

Check the CRC on the restored file before creating output. The
decoder does not rerun selection. BC01 is private to the research
runner. Older readers reject it. No TAK-C change.

## Decision

Retain NCOL as the faster encoding option. Both corpus totals
beat xz on size, encode time and encoder peak RSS. Decode lost.
See [costs and individual losses](../../research/experiments/2026-12-17-columns.md).
