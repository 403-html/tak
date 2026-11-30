# RFC 0061: Use the direct binary range split

- Status: Accepted after full enwik9 verification
- Date: 2026-11-30
- Scope: Shared streaming range decoder
- Format change: None

Bucket remainder bits use two equal frequencies. Let width be
high minus low plus one. The generic scaled calculation yields
zero exactly when code is below low plus floor(width / 2).
That position is also the boundary produced by the general
interval update. Use it directly, retaining code validation and
the existing renormalization. Preserve bit order, arithmetic,
input and output limits, and all integrity checks.

Compare with RFC 0057 on the four frozen RFC 0056 artifacts.
Run one warm-up and five paired measurements per stream.
Require exact restoration, at least 2% lower summed median
decode and comparison time overall, positive saving on both
inputs, no individual stream more than 2% slower, and peak RSS
below 1 GiB. Reproduce the frozen encoder artifacts. Upon
passing, verify the full retained enwik9 stream.

## Result

The sum of decode medians drops 2.2% overall. It drops 4.7%
on reymont and 0.6% on the enwik9 window. Every decode
restores exactly and candidate encoders reproduce the four
frozen streams. Advance to full enwik9 verification.

## Full enwik9 verification

The candidate decodes and compares all 1,000,000,000 bytes
from the frozen 237,012,080-byte stream in 301.008 s,
with 113,972 KiB peak process RSS. Retain the direct split.

[Experiment report](../../research/experiments/2026-11-30-direct-binary-range-split.md)
