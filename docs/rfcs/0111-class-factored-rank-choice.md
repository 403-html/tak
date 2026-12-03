# RFC 0111. Class-factored prediction of competing rank symbols

RFC 0110 learned only from contested final bits. Test whether all completed
runs can teach the encoder and decoder a distribution over the next symbol.
In particular, two older histories with the same front symbol may favor
different classes of next symbols. Factor each front-conditioned slice
into P(class | front, older) times P(symbol | front, class). Compare
a high-nibble and low-nibble partition with equal fixed weights.
For each partition the hidden index ranges over the 16 byte classes.
This is a nonnegative tensor network with deterministic class membership,
equivalently a classical class-based trigram. Its rank follows from
the partition. Its claim is about the value of the factorization under
matched artifact accounting.

Use TCA1's additive prediction for the final rank bit. Blend it equally
with the probability conditioned on the two available symbols under
the new distribution. In the ablation use front-conditioned symbol
counts alone. Both profiles observe every completed run. Repeat the
RFC 0110 gates, including TCA1 as a control. Reserve x-ray and xml for
transfer, then verify all of enwik9 with the mixture and ablation.

## Decoder

TCB2 (ablation) and TCF2 (class factors) inherit TCA1 framing, bounds
and rank-choice updates. Save TCA1's predicted zero frequency q for its
bias updates. For candidates a,b code with floor((q + floor(4096
S(a)/(S(a)+S(b))))/2), clamped to [1,4095]. Adapt the ordinary
residual frequency as before. Use unsigned 64-bit score arithmetic.

For previous front f store a count n(c) for every newly decoded run
symbol c, total N, and its high- and low-nibble histograms. Immediately
before an observation at N=8192 halve all symbol counts and rebuild
the histograms and N from those counts. TCB2 uses S(c)=65536(n(c)+1).

TCF2 also stores two nibble histograms for each ordered pair of front
and older bytes. Immediately before an observation at pair total T=2048
halve the total and each bin independently. Let h be the pair bin for
candidate c on one axis, and m the corresponding front-only bin plus 16.
Compute R=floor(32768(h(N+256)+32m)/((T+32)m)) on each axis. Use
S(c)=(n(c)+1)(R_high+R_low). The two ratios replace a front-only
class probability with a pair-conditioned estimate shrunk toward the
front-only estimate. The two partitions share symbol counts.

Start counts at zero. Observe the actual byte once per decoded run,
using the front and older bytes before moving it to the front, including
the initialized history at the start of a block. Increment each relevant
count and total. Both profiles reset all state at block boundaries.

## Decision

TCF2 passed all pooled screens and the transfer check. Full enwik9 saved 304 bytes over TCB2.

[Measurements](../../research/experiments/2026-12-02-rank-choice-tensor.md)
