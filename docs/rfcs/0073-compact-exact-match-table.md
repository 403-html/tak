# RFC 0073: Store the exact match suffix in one word

- Status: Accepted after full enwik9 verification
- Date: 2026-11-30
- Scope: Match predictor implementation
- Format change: None

The exact match table has 1,048,576 slots. On the benchmark
host, each slot stores a 64-bit key, a continuation byte, an
occupancy flag, and six padding bytes. Test one 64-bit word per
slot to halve the table allocation and reduce random-access
memory traffic.

The current multiplication maps each 64-bit suffix to a unique
64-bit product because the multiplier is odd. The slot index
already represents the high 20 bits of this product. Store its
low 44 bits in the entry, with an occupied bit at bit 55 and
the continuation byte in bits 56 through 63. The lookup must
match the remaining 44 bits and check the occupied bit. Keep
the same index, replacement order, and model probabilities.

Compare the RFC 0067 decoder and this layout on the four frozen
RFC 0056 streams, including the held-out reymont file. Use one
warm-up and five paired measurements per stream. Require exact
restoration and byte-identical re-encodes. Accept the layout if
each stream saves at least 6 MiB of peak RSS, no stream regresses
by more than 2% in either median wall time or median CPU time,
and all decodes stay below 1 GiB. Verify the full enwik9 artifact
if the paired screen meets these conditions.

## Paired result

The initial screen saves about 8 MiB of peak RSS on every
stream. The wide-chain enwik9 window exceeds the timing cap.
[RFC 0074](0074-pin-compact-match-table-confirmation.md)
repeats the screen with CPU affinity. All four streams meet
the memory and timing thresholds in that environment. All
96 decodes and eight candidate re-encodes match exactly.

## Full enwik9 verification

The 237,012,080-byte frozen artifact restores all
1,000,000,000 input bytes exactly. The decode and comparison
take 257.789 s with 105,832 KiB peak RSS. Retain the compact table.

[Experiment report](../../research/experiments/2026-11-30-tk32-compact-match-table.md)
