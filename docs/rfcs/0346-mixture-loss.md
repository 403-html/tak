# RFC 0346. Align the expert weight update with coding cost

The RFC 0332 gradient scales the frequency difference by the
prediction error. This corresponds to squared error. The code
length instead varies with negative log likelihood. When the
correct outcome has frequency m and the two experts differ in
observed frequency by d, the negative log loss descent direction
is proportional to d/m.

Keep the plain RFC 0343 history and the two mixture memories.
Compare both levels using a signed step of 16384 d / m, which
matches the existing step at m=2048. Also test a floor of 512
on m to cap sensitivity to rare events. As controls change both
squared error steps by factors of one quarter and four. Use i64,
truncate toward zero and clamp the new weight to 16 through
65520. Do not change the experts or coding operation. No search.

Use RFC 0335 limits and transfer rules. Require a win over both
rate controls before crediting the change in loss function.

## Decision

Keep the original step. Even the best replacement added three
bytes over plain.
See the [measurements](../../research/experiments/2026-12-29-run-context.md).
