# RFC 0262. Keep prefix history across the one MiB boundary

EX12 misses ZPAQ method 5 on the Large Corpus. MC12 wins
at a substantial time cost. Test a one-process extension of
NRETAIN through 8 MiB. Keep a single cache across the entire
file. Use RFC 0224 for four-symbol inputs. Compare a 2^21
and a 2^23 tree cap on the two text files. Try direct coding
if folding loses. Choose the smallest cap winning both files
against method 5. Require smaller complete artifacts on all
three files and lower aggregate wall times in both directions
than method 5. Report MC12 separately. Preserve the 29 earlier
file hashes up to 1 MiB. Use a 1 GB process limit, 1.25 times
xz guard and exact cmp. Reserve a longer independent text and
mixed input for transfer. No public method assignment.

## Selection

The research command small-medium accepts at most 8 MiB.
Use NRETAIN through 1 MiB. For larger inputs count byte
frequencies in the first 65536 bytes. Select QD12 if exactly
four values appear, each count is 8192 through 24576 inclusive
and every remaining byte belongs to that alphabet. Otherwise
apply [RFC 0259](0259-wide-paragraphs.md)'s line test without
a raster test. Use MW23 on a positive result and MN23 otherwise.
There is one coding pass. The alphabet and line tests use only
the input. The decoder reads the identifier.

## Private decoder

Accept the single-block subset of [QD12](0224-copy-evidence.md) for
more than 1 MiB through 8 MiB and the new ASCII identifiers
MN23 and MW23 in that same size interval. Use the existing
[direct header](0233-native-small.md). Require a 64-bit
little-endian original size at offset 4 and four little-endian
32-bit integers at offsets 12, 16, 20 and 24. Require a repeat
of that size, marker 1, coded length in 1 through twice the
size plus eight and CRC-32/ISO-HDLC over the original bytes.
The coded length includes the QD12 alphabet where applicable.
Payload begins at 28 and ends at EOF. Reject invalid identifiers,
lengths, output beyond the caller limit or method cap, missing
or extra bytes and CRC failures before writing output.

MN23 follows CN10 and MW23 follows CW10 in
[RFC 0256](0256-short-row-cache.md), including MSB-first binary
arithmetic coding, the 30-bit padding limit and line restoration
for MW23. Reset state only once. Use exactly 2^23 trees with
the low 23 bits of the hash as the first slot. The tree array
requires 256 MiB at 32 bytes per tree. A source position fits
in 23 bits. The maximum coded bit extent including padding fits
in a 32-bit unsigned integer. Old small methods retain their
1 MiB limit. This adds no stable TAK-C method.

## Decision

Keep the 2^23 cap. The smaller cap missed bible.txt by
3,005 bytes. The larger one won by 436. All three complete
files won on size. The paired corpus timing gate passed but
peak memory rose. MC12 remains smaller. See the [experiment](../../research/experiments/2026-12-20-medium.md).
