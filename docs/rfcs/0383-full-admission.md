# RFC 0383. Full validation of selective history admission

Extendedcopy passed RFC 0382 against dense Dp78. The transfer
differences were only eight and one bytes. Test the frozen
candidate on all of enwik9. Keep the two workers, split schedule,
sorters and 1 GB stage limits of RFC 0360. Use De98 and Re98
with the ordinary native encoder and fused native decoder.
Compare the complete stream with 161,154,235 bytes. Require
strict improvement, both sorted digests, exact restored bytes
and at most 25% extra time against the recorded 1402.99 and
773.57 seconds. Keep the original result if any condition fails.

Report the largest child RSS, CPU, throughput and sampled
temporary storage. This single run is not a speed ranking.
The full input includes development windows. The result
cannot establish generalization or supersede Calgary AUTO11.

## Decision

Reject for size. The complete stream grew by 6,385 bytes. Keep Dp78.
See the [measurements](../../research/experiments/2026-12-30-admission.md).
