# RFC 0060: Batch the shared stream checksum

- Status: Rejected at the enwik9 speed gate
- Date: 2026-11-30
- Scope: Shared stream implementation
- Format change: None

The streaming decoder updates CRC-32 on each byte it appends to its
output buffer. Test computing the same CRC when the buffer flushes.
Use a compile-time 256-entry table for the existing reflected
CRC-32 polynomial. The encoder can reuse the table for its checksum
prepass. Preserve initial state, byte order, polynomial, final
inversion, checksum scope, and output limits.

Use both RFC 0056 profiles on Silesia reymont and the RFC 0055
8 MiB enwik9 window. Use the four frozen streams and RFC 0057
as control. Alternate one warm-up and five paired measurements
per stream, recording decode and byte-compare time and peak RSS.
Require every decode to restore exactly and both candidate encoders
to reproduce the four streams. Require a lower summed decode median
on each input, at least 1% improvement overall, no individual stream
more than 2% slower, and peak RSS below 1 GiB. If the screen passes,
verify the full retained enwik9 stream with the candidate decoder.

## Result

The sum of medians falls by 6.3% on reymont and rises by 2.0%
on the enwik9 window. The 16-probe stream exceeds the individual
slowdown cap. All streams restore exactly and encode identically.
Reject the candidate and stop before a full enwik9 run.

[Experiment report](../../research/experiments/2026-11-30-batched-stream-checksum.md)
