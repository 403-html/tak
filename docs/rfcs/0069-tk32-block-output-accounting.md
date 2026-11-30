# RFC 0069: Account for decoded output by block

- Status: Rejected at the paired speed gate
- Date: 2026-11-30
- Scope: Streaming decoder implementation
- Format change: None

The stream decoder validates a block's output extent before
writing any bytes from it. It also increments the restored
byte count with checked arithmetic for every byte. Compute
the checked end position once at block entry and record it
after the block finishes. Keep output buffering, window
updates, match distance validation, CRC, and model updates.

The validated end position must fit in u64 and stay within
the declared output length. Both literals and matches retain
that check. Any I/O or payload error stops the decoder
before it starts another block.

Compare with RFC 0067 on the four frozen RFC 0056 artifacts.
Use one warm-up and five paired runs per stream. Require
exact restoration, reproduced encodes, positive summed
median savings on both inputs, at least 2% overall, no
stream more than 2% slower, and less than 1 GiB peak RSS.
If the screen passes, verify the full retained enwik9 stream.

## Result

Summed decode medians rise 2.408% on the enwik9 window and
0.135% on held-out reymont. The 16-probe enwik9 stream
exceeds the 2% slowdown cap. All 48 decodes restore exactly
and the candidate reproduces all four encoder artifacts.
Reject the candidate before full-file verification.

[Experiment report](../../research/experiments/2026-11-30-tk32-block-output-accounting.md)
