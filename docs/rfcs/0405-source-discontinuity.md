# RFC 0405. Discount copy state on source discontinuities

Two consecutive five-run lookups can retrieve symbols from
unrelated places. Even when the first prediction succeeded,
carrying its confidence into a different source can cost bits.
A byte bigram cannot recover the positions of both earlier
occurrences or the posterior from earlier rank decisions.

Keep DM02's newest forecast. Unlike RFC 0366, never override
it or seek an older match. Store each source run index modulo
four in the two spare bits of each five-byte slot. A mismatch
with the preceding source index plus one proves discontinuity.
A match can be accidental. Skip the check if either is absent.

On a mismatch halve the hot contribution to the transition.
Keep cold entry unchanged. Compare this rank-two matrix product
(Break) with the fixed DM02 transition and a placebo that
discounts when the phase advances by one instead (Invert).
Compare with the matched RFC 0357 classical gradient both with
and without the mismatch discount (Gradient and Fixed). Keep
all emissions, evidence, and later corrections identical.
Use DB05, DI05, DG05 and DF05. No new public identifiers.

Require Break to beat all four controls on development total
and DM02 on two windows. Repeat all comparisons on both
transfer panels before attributing a gain to the transition.
Use RFC 0404 panels, time, exactness and resource gates.
Stop at first failed panel. No rank increase.

## Decision

Reject. Break beat Invert by 157 bytes and Gradient by 3,575
but lost two against DM02. No transfer or tensor win.
See the [report](../../research/experiments/2026-12-31-interactions.md).
