# RFC 0360. Validate the persistent copy chain on full enwik9

RFC 0357 persist cleared development and both transfer panels.
Freeze Dp78 and Rp78. Test one full stream against the recorded
Dg58 size of 161,189,451 bytes. Require strict improvement,
exact restored bytes and both sorted hashes from RFC 0333.
Keep the split procedure, two workers, compact conditional
counts, ordinary native encoder and fused native decoder.
Do not select anything using this full file.

Enforce the existing 1 GB codec budget at each stage. Record
wall time, CPU, peak child RSS and sampled disk lengths and
allocations with hard links counted once. Allow at most 25%
extra time against the recorded Dg58 encode and fused decode
of 1466.23 and 728.68 seconds. Single runs are preliminary.
Keep existing decoders. No permanent stream identifier.

## Decision

Retain Dp78 as the smallest measured full enwik9 stream. It saved
35,216 bytes, passed both time limits and restored the exact
input within budget. The full comparison includes the suffix
tables and the posterior together. It does not isolate a tensor-
only saving.
See the [report](../../research/experiments/2026-12-29-support.md).
