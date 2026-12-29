# RFC 0359. Reuse slots and scale all suffixes

The two strongest RFC 0355 arms met the size threshold and
missed the decode limit. Each rank decision currently divides
for every bank, even for an empty row. Precompute the 45 possible
half-stretch indices by count pair. Cache each slot index during
lookup for the next update. Skip empty rows and leave their
features zero. Inserting a successor cannot invalidate a cached
address because the banks occupy disjoint ranges.

Verify the optimized implementation against RFC 0355 quadruple
by normalizing the private markers. Then use four times half
stretch for every suffix in three, four or six banks starting
at depth three. This tests whether shorter histories were also
learning too slowly. Apply the RFC 0352 gates without relaxation.
Retain one worker. Do not select based on the transfer panels.

## Decision

Reject. Reuse reproduced the original hashes after marker
normalization but took 28.4% longer to decode than Dg58. Wide
took 26.6% longer. The smaller tables missed the size threshold.
See the [report](../../research/experiments/2026-12-29-support.md).
