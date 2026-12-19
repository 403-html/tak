# RFC 0250. Does a run-length transition change trust in local mass?

Two sorted histories may end in the same bytes and even the same two
run symbols, but enter a singleton run from different length regimes.
A model of adjacent bytes alone cannot identify that transition.
Test whether the recent-versus-pair mass contrast predicts the next
rank differently after entering and leaving singleton sequences.

Use the RFC 0249 boundary model. On rank bits let d equal the
16-run feature minus the pair feature. Let a and b be +1 for
singleton runs and −1 for longer runs, older first. Initialize
both to +1. Fit linear weights on ad and bd. Compare adding abd
with a full four-cell table of transition-specific corrections
on d. The interaction model is a fixed rank-two tensor train
with learned middle cores. Its contraction per lane is

    [1,a] [[0,w_b],[w_a,w_ab]] [1,b]^T d

Use the same histories, lane, base weights and training rule.
Scale the contrast by one half. Zero the additional inputs on
length bits. Use all Calgary files for development. Require at
least 0.1% total saving over both additive and dense controls,
a win over no history and encode time below xz. Reject byte
errors or a 1 GB limit violation. Use the RFC 0249 transfer
split for a survivor. No new stream before these checks.

## Decision

Reject. The rank-two contraction and dense table tied on total bytes.
The additive model used just five more bytes. This tests one fixed
basis only. It gives no evidence that larger ranks would help.
See the [pilot table](../../research/experiments/2026-12-17-mass.md).
