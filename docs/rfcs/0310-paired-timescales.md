# RFC 0310. Contract successor evidence across two timescales

For each candidate symbol s, the last two distinct run symbols f,o
can favor s over different time horizons. Does it matter if both
favor it on the same horizon? A bigram misses o. RFC 0110 learned
embeddings of joint history pairs. Here use two fixed nonnegative
factors per symbol drawn from the existing 64 and 32768 transition
windows. No rank increase or learned side information.

For h in {64,32768} define A_h(x,s) as floor(65536 times the
transition count x to s divided by one plus all transitions out
of x). For each s the matrix over f,o has rank at most two before
adding priors. Compare these scores on the last rank suffix bit.

- Aligned: A64(f,s) A64(o,s) + A32768(f,s) A32768(o,s).
- Crossed: swap the two o factors.
- Pooled: half the product of the two horizon sums, rounded down.
- Additive: sum all four counts after normalization, times 32768.

The additive model tests whether adding older evidence alone suffices.
The pooled model is rank one. The crossed model has the same rank
as aligned. Use the same four inputs, one feature, identical updates
and identical coding for each. Add 65536 to each candidate score,
normalize the left share to 4096 by flooring and take half the log
odds from the existing table. Zero the additional feature elsewhere.
Use u64 arithmetic throughout the contraction. Reset at piece boundaries.

Require the RFC 0308 screening and transfer gates. Credit alignment
only if it also beats every control. Use separate private identifiers.

## Decision

Reject. Aligned saved 30 bytes over the parent, crossed added 12,
pooled saved 35 and additive saved 258. There is no evidence for
increasing rank. RFC 0312 follows up on the additive control.
See the [report](../../research/experiments/2026-12-28-density.md).
