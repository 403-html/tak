# RFC 0208. Detect repeated row structure inside mixed streams

RFC 0207 loses 18,130 bytes to ZPAQ method 5 on Canterbury.
The first 512 KiB may contain prose while later bytes are a raster
or structured data. Detect a useful stride from decoded history
every 4096 bytes. Sample the preceding 3584 bytes in steps of
13. Minimize total bit disagreement at offsets 8 through 512,
breaking ties toward smaller offsets. Require at most one bit
per sample and strictly less than 75% of adjacent disagreement.
Use zero stride otherwise. No offset or boundary metadata.

Replace four upper contexts with the byte above, its pair with
the previous byte, three bytes centered above and the byte above
paired with the one two rows above. Compare a second arm using
all eight upper slots for row contexts. Keep orders 0 to 3 for
both. Use the same input, complete accounting and gates as 0207.
Require both totals to fall relative to continuous prediction.
If the gap remains, measure by file before changing the model.

## Decision

Both arms passed the sequence size screen. Retain the eight-key design for
study. Its spreadsheet result missed the member gate. Continue with 0209.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
