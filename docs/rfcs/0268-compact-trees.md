# RFC 0268. Find the smallest usable tree cap

RFC 0267 cleared the size and memory gates in screening.
Halve the tree count once and twice. Use the same input order,
selectors and updates. Recommend the smallest cap that keeps
the Calgary total below 714,518 bytes, both enwik9 endpoint
sizes below PPMd and peak RSS under 16 MiB. Keep the 1.25
times xz guard. Measure after freezing and keep the original
16 MiB trial as control. No filename tests or trial encoding.

## Experimental decoder

TN17, TW17 and TR17 follow CN10, CW10 and CR10 respectively
in [RFC 0256](0256-short-row-cache.md). Replace the upper
tree count by 131072 before masking the hash. Keep the two
probes, tag, replacement rule and write order. The tree array
needs at most 4 MiB. Keep SP01 unchanged for long lags.

Use the same little-endian lengths, direct marker 1, MSB-first
coder and CRC over restored bytes. Enforce both the caller
limit and 1 MiB maximum. Reject unknown identifiers, incorrect
extents, excess padding reads and CRC errors. No external
model, TAK-C assignment or change to old decoding.

## Decision

Retain the 17-bit cap as NTINY for research. The 16-bit cap
failed the Calgary screen by 6,610 bytes for a strict win.
See the [measurements and configurations](../../research/experiments/2026-12-20-tiny.md).
