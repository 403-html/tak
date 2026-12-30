# RFC 0382. Compare extendedcopy with the dense Dp78 implementation

Extendedcopy tied farbank on endpoints. That comparison remains
closed. Its development size is five bytes below the older dense
Dp78 result and the table allocation is 309,248 versus 2,555,904
bytes. Is it worth testing as a smaller implementation of the
full profile? Freeze extendedcopy. Do not select any other arm.
This follow-up uses familiar data. It cannot prove generalization.

Re-encode with dense Dp78 and extendedcopy under the RFC 0379
pilot conditions. Check all hashes against the recorded streams
and compare every decoded byte. Require smaller complete sums
than dense on all three panels before a full size trial. Repeat
decoding with one warm-up and five alternating measured passes
per panel. Start with dense. Require at least 1 MiB lower decoder
peak RSS, at most 10% median time growth and three or more paired
times within 10% on each panel. Preserve the 1 GB limit.

## Decision

Advance extendedcopy to RFC 0383. All three sums fell against dense. Each panel saved more than 2 MiB of peak decoder RSS.
See the [measurements](../../research/experiments/2026-12-30-admission.md).
