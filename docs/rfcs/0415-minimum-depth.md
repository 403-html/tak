# RFC 0415. Minimize weighted decision count

RFC 0414 Local used 65,360 fewer binary decisions but added
771 bytes. A median cut ignores the next split. Does minimizing
weighted depth across the whole quartet do better? Use the
same three mass sources and classify every interval identically.
Keep the original final pair predictor. Test Near, Far and
Edge (DN15, DF15 and DE15). No public method.

For positive weights a,b,c,d, the balanced cost is twice
their sum. Isolating a first saves a − c − min(b,d) weighted
decisions with an optimal remaining split. Isolating d first
saves d − b − min(a,c). Take the larger positive saving,
favoring a on ties. In a triple isolate the heavier end,
favoring the first on ties. Check the result against all
five ordered trees for weights one to eight.

Use RFC 0414 limits and stop conditions against Triple.
Require fewer decisions than the matching RFC 0414 arm to
credit the depth objective. Report actual bytes separately.

## Decision

Reject. Near saved 68,333 decisions against Equal but added 808
bytes. All three builds lost to their corresponding median cuts.
See the [report](../../research/experiments/2026-12-31-quartets.md).
