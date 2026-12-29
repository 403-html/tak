# RFC 0361. Separate suffix counts from the persistent copy chain

Does the RFC 0357 chain still help when the three histogram
inputs disappear? Cross presence of the inputs with presence of
the frozen chain. Use compact Dg58, plain Dp67, Dp78 and a
chain-only arm. The last uses the same five-symbol key, slot,
newest successor and singleton flag as Dp78. Store the key in
bits 0 through 39 of a u64, successor in 40 through 47, singleton
in 48 and validity in 49. Use 65,536 slots. Update after each
complete run. Use the original Dg58 input width.

Freeze all four builds before replaying the three development
windows, both enwik9 endpoints and 18 Calgary members. Use the
RFC 0351 launcher and accounting. Require all historical hashes
and exact reconstruction. Report bytes saved with each component
and interaction. A positive interaction means the combination
saves more than the two isolated savings together. This diagnostic
cannot promote a method. Use one worker and 1 GB per process.

Decision. Keep both for size. Each still helps in the presence
of the other on all three panels. Reject bare as a replacement.
See the [component measurements](../../research/experiments/2026-12-29-budget.md).
