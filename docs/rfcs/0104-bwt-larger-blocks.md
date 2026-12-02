# RFC 0104: Double the block-sorting window

- Status: Retained for full enwik9 research selection
- Date: 2026-12-02
- Scope: Maximum-compression encoder research
- Format change: Experimental TBR4 block profile

The full TBR1 stream reduces enwik9 by over ten million bytes.
Test whether larger blocks group more repeated suffix contexts
and lower the complete size. Use 128 MiB blocks, the existing
sorter and TBR1 run model. Extend the run-length magnitude cap
to 27. Use a distinct magic because block and magnitude limits
affect decoding. The 64 MiB decoder must reject that magic.

Take 128 MiB at each RFC 0097 offset. Compare complete artifacts
with the 64 MiB encoder on those same extents. Require at least
0.5% pooled enwik9 savings and under 1 GiB measured peak process
RSS in both directions. Verify all 18 Calgary files and require
no larger independent-file aggregate against TBR1. If all pass,
verify full enwik9, then compare with the 201,435,536-byte target.

## Decoding differences

Use the TBR1 layout with magic TBR4 and a 128 MiB block limit.
The length magnitude cap is 27. The zero probability update
and arithmetic operations follow TBR1. The sorter and inverse
use the declared block extent. Other TBR1 field checks apply.

Use the [RFC 0101 build commands](0101-adaptive-bwt-runs.md).
Append `TBR4` to the wrapper encode command. The wrapper reads
the magic to select the decoder model.

## Screening result

The larger block saves 1,926,642 bytes (3.207%) across the
two 128 MiB windows. Calgary ties TBR1 on each independent
file. Every candidate restores exactly within the memory cap.

[Experiment report](../../research/experiments/2026-12-02-bwt-larger-blocks.md)

## Full enwik9 result

TBR4 uses 196,977,201 bytes and restores all one billion bytes
exactly. It is 2,458,335 bytes below tuned xz and 22,799 bytes
below the nominal M2 ceiling. Encode and decode peak process
RSS is below 1 GiB. Keep TBR4 for full enwik9.

On Calgary, TBR4 alone totals 869,058 bytes for 18 independent
files, 16,658 bytes below stock xz -9 with one thread. The best
per-file selection across the verified profiles is 845,335 bytes.
