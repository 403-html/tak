# RFC 0065: Read bit reservoir boundaries in chunks

- Status: Rejected at the paired speed gate
- Date: 2026-11-30
- Scope: Shared range decoder
- Format change: None

A read that crosses the current reservoir can consume its
remaining bits together, refill, and consume the next chunk.
The current decoder takes the slow path one bit at a time.
Test a refill loop that copies at most 32 requested bits in
the original order. Retain the input bounds, zero padding,
read errors, and range-decoder arithmetic.

Use RFC 0061 as control. Screen the four frozen RFC 0056
streams. Use one warm-up and five paired measurements per
stream. Require exact restoration, byte-identical encoding,
positive savings in summed decode medians on both inputs,
at least 2% savings overall, no stream more than 2% slower,
and peak RSS below 1 GiB. If the screen passes, restore the
full retained enwik9 stream with the candidate decoder.

## Result

The sum of decode medians falls 9.286% on reymont and rises
1.153% on enwik9. The 16-probe enwik9 stream and 64-probe
reymont stream exceed the slowdown cap. All 48 decodes
restore exactly and the encoder artifacts reproduce. Reject.

[Experiment report](../../research/experiments/2026-11-30-tk32-bit-reader-chunks.md)
