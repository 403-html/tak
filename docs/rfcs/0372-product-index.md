# RFC 0372. Split one product between set and tag

Can the copy bank fit in 8,192 entries without accepting false
matches? With only 13 set bits the RFC 0369 proof fails. The
positive key difference 903 times 2^28 gives high word 8191
in the 64-bit product at that width. Keeping only the low
28 bits of the original key no longer gives a safe rule.

For depth five compute the low 40 bits of the product of the
40-bit key and 0x9e3779b97f. The multiplier is odd. The product
therefore permutes the 40-bit values. Use high product bits
for the address and low 28 for the tag. Even the smallest
layout has 12 set bits plus 28 tag bits. The two parts jointly
identify the original key. No additional storage or side data.
Keep the other banks unchanged with 8,192 entries each.

Compare 32,768, 16,384 and 8,192 long entries under this rule
against RFC 0371 tiny at the original 32,768. Use the same
paired control and pilot limits as RFC 0371. The 32,768 arm
isolates the address change. Require exact restoration, at most
0.02% growth and at most 10% slower pooled decoding against
paired. Transfer the smallest qualifying reduced layout only.
Apply the same gates on each transfer panel. A failed clock
can motivate a separate confirmation without erasing that result.

Decision. Micro passed the pilot gates. Check it again under RFC 0374.
See the [report](../../research/experiments/2026-12-29-allocation.md).
