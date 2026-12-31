# RFC 0413. Factor the exact counter transition

RFC 0193 materialized two next pairs per 16-bit state.
RFC 0294 changed only the decay. The hit update depends only
on the hit count. The other update depends on its own count
and a single rescale flag. Can a 512-byte table for the
second update and a 256-byte hit table improve locality?

Compare DT04 against Split, using dynamic bit indices, and
Hoist, choosing the observed side once before the loop.
Include Direct with the original arithmetic and the same
hoisting. Keep sequential collision order. Check every
pair and both bits against the original update. No change
to probabilities, stream, tensor model or decoder limits.

Apply the RFC 0412 protocol to all four arms with rotating
starting order. Transfer only the fastest qualifying arm
and the reference. Credit tables only for a win over Direct.
Use the same 2% time and four paired win criteria and exact
restoration. Stop if none pass.

## Decision

Reject. No arm lowered median time or won four pairs. All outputs
matched.
See the [report](../../research/experiments/2026-12-31-order.md).
