# RFC 0321. Validate four sources on full enwik9

Freeze RFC 0319 four after the 23 file screens. Retain the original
divisions. RFC 0320 fell short of its 5% decode gate. Follow the
RFC 0299 split protocol with a 1 GB codec budget, two model workers
and the default inverse index. Compare the complete artifact with
161,425,272 bytes from DH01. Verify both sorted digests, the input
digest and every restored byte. Use the same token transform.

Require a strict size improvement and no more than 25% extra time
per operation against the recorded DH01 runs (1379.36 seconds to
encode and 641.77 to decode). Count all scratch and output file
lengths separately from input. Report one preliminary run. No
stable identifier. Retain DH01 if the benefit fails to scale.

## Decision

Keep Df49 as the smallest measured research artifact on enwik9.
It saved 105,096 bytes and restored the full input within budget.
It uses the additive model. No product term was retained.
See the [report](../../research/experiments/2026-12-28-priors.md#5-full-enwik9).
