# RFC 0302. Dampen high-curvature updates in the run mixer

When predictors agree, their squared feature norm can make one
gradient step large. Test one Newton approximation to the implicit
logistic update. At score z in base-two units divided into 256 steps,
the probability slope is ln(2) p(1-p)/256. The derivative of the
4096-scale error with respect to the dot product includes a further
division by 65536. For feature energy E, approximate the denominator
as 16384 + floor(11 E q (4096-q) / 2^40), where q is the predicted
zero frequency. The constant 11/16 approximates ln(2).
Use a u128 intermediate. Compare a fixed half step and a constant
curvature bound using q=2048. Apply to all three RMG0 rows.
No extra predictor inputs or data. Keep RFC 0300 screening rules.

## Decision

Reject. All three grew. The Newton update added 14 bytes.
See the [screen and patches](../../research/experiments/2026-12-28-successors.md).
