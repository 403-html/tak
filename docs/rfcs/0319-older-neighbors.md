# RFC 0319. Extend the additive neighborhood

RFC 0312 found little value in separate forward histograms for older
symbols. RFC 0316 found more value in pooling both directions.
Does a third distinct symbol help this pool? Compare the first
three and first four move-to-front symbols with the first two.
Use exactly the mixed rate rule and priors for every source.
The order starts with the existing byte permutation. No rank or
table capacity change. Work per interval grows with source count.

Apply the same RFC 0314 gates. Only advance the smallest passing
arm. Check decode time against a contemporaneous DH01 control on
the transfer panels. Limit additional time to 25% pooled. Preserve
results even if the added work rules out adoption.

## Decision

Advance four to full validation. It saved 1,083 development bytes,
641 endpoint bytes and 1,011 Calgary bytes.
See the [report](../../research/experiments/2026-12-28-priors.md).
