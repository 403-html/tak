# RFC 0421. Check compact storage across the full DT04 column

Does RFC 0420 still save memory after a worker sees up to
125 million sorted bytes? Dense buffers may dominate at scale.
Freeze the fused Triple and Zero binaries from RFC 0420.
Replay all eight verified enwik9 pieces one at a time.
Decode to a temporary file then re-encode that exact file.
Alternate the starting model between pieces. Compare payloads
byte for byte and require both full sorted digests from RFC
0409. Verify the input file digest and all 408 framing bytes
by retaining the original framing. Reject any discrepancy.

Limit each worker to 480 MB, the controller to 40 MB and
temporary data to one sorted piece and one payload. Include
worker startup and output writes in times. Exclude the
controller's verification passes. No sorting or expansion.
Require lower maximum child RSS and at most 5% more summed
time in each direction for a large-piece recommendation.
Otherwise restrict any recommendation to the passing pilots.
This single scale check cannot establish a throughput gain.
No stream changes or new benchmark records.

## Decision

Keep Zero as an opt-in research build. All eight re-encoded
payloads matched, as did both sorted hashes. Peak worker
RSS fell 724 KiB on encode and 1,152 KiB on decode.
Both clocks passed. This experiment excludes the sorters.
See the [report](../../research/experiments/2026-12-31-quartets.md#5-full-column-check).
