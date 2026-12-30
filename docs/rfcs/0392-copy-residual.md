# RFC 0392. Does the copy forecast need calibration?

A successor of a five-run context may disagree with the majority
following its final three runs. Is the Dt90 probability assigned
to the copy bit biased differently in these cases? Separate rank
and singleton decisions. Ignore decisions without a copy bit.
Use the sign of the existing three-run log odds to distinguish
support, opposition and neutral evidence.

On each RFC 0390 development window collect the count, correct
copies, total probability assigned to copy and summed Bernoulli
variance in each cell. Require identical encoder and decoder
counts, exact recovery and unchanged Dt90 stream hashes. Use
one worker and 1 GB per process. Consider a causal correction
only if at least one cell has the same residual sign across all
windows and its absolute pooled residual exceeds three square
roots of summed variance. This is a screening threshold. The
decisions are dependent. Do not treat it as a significance test.
No tensor, stream or parameter changes.

## Decision

Both directional rank cells passed. No singleton cell passed.
Advance rank calibration only. See the [report](../../research/experiments/2026-12-30-calibration.md).
