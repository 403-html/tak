# RFC 0071: Overwrite the oldest history byte directly

- Status: Initial paired screen misses the per-stream gate
- Date: 2026-11-30
- Scope: Streaming decoder implementation
- Format change: None

The output history currently pops its oldest byte and pushes a
replacement when full. Test a vector with a write cursor. While
the window grows, append at the cursor. When full, overwrite
the byte at the cursor. Advance and wrap the cursor in either
case. For a match, read the position at the validated distance
behind the next write position, wrapping if needed.

Preserve history length, allocation bound, overlap semantics,
output limits, CRC coverage, and adaptive update order. Reject
zero distances and distances greater than current history. The
cursor wraps at the existing logical capacity, which can be
smaller than the physical allocation.

Compare with RFC 0067 on the four frozen RFC 0056 streams.
Use one warm-up and five paired measurements per stream.
Require exact restoration, byte-identical encodes, positive
summed median savings on both inputs, at least 2% overall,
no stream more than 2% slower, and peak RSS below 1 GiB.
Verify full enwik9 if the screen passes.

## Initial result

The sum of decode medians drops 16.511% on enwik9 and
1.374% on reymont. The 16-probe reymont stream is 2.6%
slower, exceeding the 2% cap. All 48 outputs restore
exactly and all four encodes reproduce. The frozen inputs
exercise window growth. A separate wrap test covers
the full-window behavior at a small logical capacity.

[Experiment report](../../research/experiments/2026-11-30-tk32-direct-history-ring.md)
