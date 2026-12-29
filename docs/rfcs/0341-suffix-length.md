# RFC 0341. Predict length from suffix successors

RFC 0339 predicts which byte follows a suffix. Can past successors
also predict how long that byte persists? Keep depths two to four
and the inverse order from RFC 0340. For each stored successor keep
floor(log2(length)) as one byte. Update after the whole run.

At length magnitude level j, use records with magnitude at least j.
The fraction equal to j predicts termination. Use the same half-count
and stretch as the rank split. Compare all recorded successors,
only those equal to the current decoded byte, and that same-byte
rule at level zero only. The first run has no records. Use the
existing three inputs in separate length groups. No side information
or new public method. The extra history costs 1,572,864 bytes before
alignment. Follow RFC 0335 and also require improvement over union.

## Decision

Do not advance. Same-byte lengths saved 515 bytes against Dg58,
including 450 already saved by rank prediction.
See the [measurements](../../research/experiments/2026-12-29-memory.md).
