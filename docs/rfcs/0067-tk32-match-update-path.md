# RFC 0067: Skip literal bookkeeping during copied matches

- Status: Initial paired screen misses the per-stream gate
- Date: 2026-11-30
- Scope: Shared streaming decoder
- Format change: None

At match start the decoder sets phase to None, clearing the
phase-specific prediction caches. Copied bytes update the
full adaptive byte and context distributions. They never
produce a pending literal prediction.

Give decoded match bytes a separate update path. Update
every existing count and history in the same order. Skip
the phase model's repeated clearing of its already-empty
literal caches. Leave literal decoding, encoder updates,
integrity checks, and the range coder intact.

Compare with the RFC 0061 decoder on the four frozen RFC
0056 artifacts. Run one warm-up and five paired measurements
per stream. Require exact restoration, reproduced encodes,
at least 2% lower summed medians overall, positive savings
on both inputs, no individual regression over 2%, and peak
RSS below 1 GiB. A passing candidate advances to full enwik9.

## Initial result

The sum of decode medians falls 6.597% on reymont and 8.614%
on the enwik9 window. The 64-probe enwik9 stream is 2.48%
slower, exceeding the 2% cap. All 48 decodes restore exactly
and the candidate reproduces all four streams.

[Experiment report](../../research/experiments/2026-11-30-tk32-match-update-path.md)
