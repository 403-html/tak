# RFC 0070: Validate the sliding window once per match

- Status: Rejected at the paired speed gate
- Date: 2026-11-30
- Scope: Shared streaming decoder
- Format change: None

After validating a match's distance and output extent, check
once that the distance fits the current history window. Split
the copy at the point where the window fills. During growth,
advance the source index by one for each emitted byte. Once
the window is full, each emitted byte evicts the oldest byte,
so the source index relative to the front stays constant.

Keep the order of byte, CRC, output counter, and model updates.
The copy reads each source byte before emitting its destination.
This preserves overlap even when the source refers to bytes
produced by the same match. A failed output write stops the
copy. Reject zero distances and distances outside the window
before any indexed access.

Compare with RFC 0067 on the four frozen RFC 0056 streams.
Use one warm-up and five paired measurements per stream.
Require exact restoration, identical encodes, at least 2%
lower summed medians overall, positive savings on both
inputs, no individual slowdown over 2%, and peak RSS under
1 GiB. Verify the full retained enwik9 stream on success.

## Result

The sum of decode medians falls 1.766% on reymont and rises
1.250% on the enwik9 window. The 64-probe reymont stream
exceeds the individual slowdown cap. All 48 decodes restore
exactly, and all four candidate encodes reproduce. Reject.

[Experiment report](../../research/experiments/2026-11-30-tk32-match-window-copy.md)
