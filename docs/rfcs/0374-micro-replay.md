# RFC 0374. Confirm the smallest history layout

Freeze the RFC 0372 micro decoder against RFC 0369 paired.
The 75% reduction in table bytes might be offset by other
allocations or a slower decoder. Reuse the RFC 0370 procedure
and 1 GB limit. Encode once per input and method. Require
identical hashes to screening, one warm-up, five alternating
measured passes and exact comparison after each decode.

Require no more than 0.02% size growth and 10% median time
growth per panel. Require at least three of five paired times
within that time limit per panel and at least 512 KiB lower
maximum measured decoder RSS on each panel. Do not select
another layout from these timings. This is a pilot memory
option. It cannot replace the complete enwik9 record.

Decision. Keep micro for memory research. All 15 pairs met the
clock limit. Peak RSS fell by at least 896 KiB in each panel.
See the [report](../../research/experiments/2026-12-29-allocation.md).
