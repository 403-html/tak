# RFC 0416. Correct for unequal branch sizes

Near cut the number of decisions further than Local but
increased size. Both share balanced priors with DT04.
After a cut with one symbol on the left and three on the
right, an empty histogram still assigns half its mass to
each branch. Does this explain the loss?

Keep the RFC 0414 Local tree. On unequal suffix decisions
allocate the prior observation of each of the 20 live
histograms uniformly across symbols (Prior). Separately
add a signed feature for the wider branch to the three
linear estimators (Sign). Test both (Joint). Give all three
the extra slot, zero unless enabled. Use DP16, DS16 and
DJ16. No public method.

Use the RFC 0414 panels and gates. Require identical path
counts to Local on every window. Compare against both Local
and the original Triple. A partial recovery alone cannot
advance to full validation.

## Decision

Reject. Joint recovered 223 bytes against Local but still added
548 over DT04. Every path count matched Local.
See the [report](../../research/experiments/2026-12-31-quartets.md).
