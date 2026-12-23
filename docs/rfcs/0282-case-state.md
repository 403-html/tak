# RFC 0282. Latent capitalization regimes

A word may keep a typical case over distant visits. A heading
may capitalize a sequence of otherwise unrelated words. An
adjacent byte pair cannot track when earlier words in that
sequence disagreed with the word-specific pattern. Use a
two-state matrix product over first letters to switch between
spelling and surrounding structure. Inside words use a separate
state. Compare with a classical adaptive gradient with identical
emissions, inputs and observations, and a single joint model.
These are new case predictions outside the RFC 0277 setting.

Keep the exact lowercase payload and frame from RFC 0281.
Require a strict matched win on the pooled case stream and
0.1% over RMG1 on complete files. Compare all arms before
transfer. Use the same limits and checks as RFC 0280. Do not
increase rank. No changes to the CLI.

## Decision

Reject. The rank-two filter saved 64 bytes over the matched
gradient but lost 7,285 to the joint predictor. The entire stream
lost to RMG1. No rank increase.
See the [report](../../research/experiments/2026-12-21-collation.md).
