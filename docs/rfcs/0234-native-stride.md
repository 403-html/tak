# RFC 0234. Carry short-row selection into native framing

FAST12 loses to method 5 on kennedy.xls. MIX12 fixes it in the
Python runner, but startup can dominate other Canterbury inputs.
Use the RFC 0233 frame with the MIX12 selector. Test whether one
native route can win all five comparisons against method 5 on
each standard Canterbury member while preserving Calgary.

Compute the best qualifying lag instead of accepting any match.
Prefer the shortest lag in a tie. Use MS12 through lag 56.
Keep RBC1 above that and the RFC 0233 default when no lag qualifies.
Use the original MS12 payload decoder and direct marker. Share the
native decoder and the 1 MiB output cap. Reject unknown methods.
Do not add a new wire identifier or guess file types by name.

Repeat the RFC 0233 trial on Canterbury with MIX12 as byte control.
Compare all Calgary files to their prior hashes. Repeat timed Calgary
comparisons for the combined policy. Require lower size, median wall
time in both directions and both peak memory values than ZPAQ method 5
on every file for a joint win. Keep failures visible. Reserve
/usr/bin/patch and /usr/bin/gzip for a single transfer screen.
Require byte identity with MIX12, exact restoration, the same decimal
GB limit and zero trial encodes. No new enwik9 route.

## Decoder and command

Use small-mix INPUT OUTPUT. Extend the shared small-unpack reader
from [RFC 0233](0233-native-small.md) to accept the four bytes
MS12. Use the existing [MS12 predictor](0217-record-identifiers.md).
All bounds and frame fields stay fixed. Only the single-block
subset through 1 MiB is supported here. No selector runs at decode.

## Decision

Retain NMIX12 for small-file research. Both it and the original
MIX12 passed all 145 comparisons. Native framing reduced both
total times on each corpus at unchanged size. Its two binary
transfer screens also passed. See the [complete results](../../research/experiments/2026-12-17-native.md).
