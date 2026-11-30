# RFC 0076: Read contiguous parser keys in one operation

- Status: Accepted after paired confirmation
- Date: 2026-11-30
- Scope: Streaming encoder implementation
- Format change: None

The streaming parser reads an eight-byte key through eight
separate byte lookups. Most keys are contiguous in the
already loaded ring. Ensure the key extent once and load
the same big-endian value from a slice. Keep the byte path
for a key that crosses the ring boundary or starts before
live history. Return no key when fewer than eight input
bytes remain.

Test the wide-chain encoder on Calgary book1, the frozen
8 MiB enwik9 development window, and held-out reymont. Use
the decoder from the control commit to verify every result.
Charge the complete artifact and require exact byte
restoration and byte-identical artifacts. Run one warm-up
and two measured pairs on logical CPU 0 as a screening step.
Continue to five additional measured pairs if the sum of
median encode times improves by at least 2%, no input
regresses more than 2%, and the candidate peaks below 1 GiB.
Apply the same thresholds to the five-pair confirmation.

## Result

The sum of median encode times falls by 6.866% in the
screen and 5.956% in confirmation. All three inputs
improve in both rounds. All 48 decodes restore exactly,
and each of the 24 pairs of artifacts matches. Peak
encoder RSS stays below 1 GiB. Retain the key read.

[Experiment report](../../research/experiments/2026-11-30-tk32-contiguous-parser-key.md)
