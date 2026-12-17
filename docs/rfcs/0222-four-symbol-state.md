# RFC 0222. Persistence of long matches in small alphabets

A repeat that survives many symbols can enter a copying regime.
An adjacent pair cannot distinguish this regime from accidental
agreement in a four-symbol alphabet. Compare a rank-two matrix
product with a classical adaptive mixture. Both see exactly the
same order-four and order-seven counts, the last matching position
for an eleven-symbol suffix, and the same match outcomes and lengths.

The base emission backs order seven off to order four with 128
pseudo-observations. The second emission predicts a copy with
probability 63/64 and distributes the remainder uniformly across
other symbols. Learn copy success by match length capped at 32.
The classical control infers the mixing weight from the observed
success rate corrected for chance agreement. The two-state arm
uses the same prior but transitions from the previous posterior
with probability 7/8 of persistence on a continued match. Reset
after a miss. Use integer arithmetic. Compare a base-only arm.
Transmit four sorted symbols and include them in every size.

Require smaller complete output than EX12 and method 5 on the
four-symbol Large Corpus input. Require a strict improvement over
both controls and independent transfer to select rank two. Freeze
before testing the two high bits of each byte in Calgary pic and
book1 as four-symbol controls. These derived probes do not count
as corpus results. Reject any transfer regression above 1.25 times
EX12. Use RFC 0220 limits and comparisons for any promoted profile.

## Decision

Reject the persistent copy state. It lost 6,533 bytes to the
length control on the development input. That control failed the
pic projection. Use the same match length and emission definitions
as 0224 below, except w = floor(4 * max(0, floor(QH/N) - Q/4) / 3).
For a continued match use floor((7 * posterior + w) / 8) in the
state arm. Posterior is floor(Q * w * emission / mixture_mass)
for the observed symbol using the actual weight for this step.
Use w = 0 without a match or in the base-only arm. Start H,N at
1,4 in every length bin. The 0224 correction is a separate proposal.

[Measurements](../../research/experiments/2026-12-17-large.md).
