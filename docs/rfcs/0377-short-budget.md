# RFC 0377. How little short history is enough?

The copy capacity effect in RFC 0375 was concentrated on
development. Test the opposite budget decision. Hold the
shared long bank at 8,192 entries. Keep eight observations
per context. Compare 2,048, 1,024 and 512 entries per short
bank against micro. Use the same high product bits and paired
replacement with 24 low tag bits. The smallest set supplies
the other eight bits. Test key reconstruction at the boundaries.

Require half the micro table allocation or less, 0.02% or
less size growth per panel and no more than 10% slower pooled
decoding. Run the same complete pilot streams, one worker
and 1 GB per process. Reject any restoration failure. Transfer
the smallest qualifying allocation only. If it passes both
panels, require repeated decoder measurements and a measured
memory reduction before retaining a research profile.

Decision. Advance slimshort to repeated decoding. Pocket
missed the development time limit. See the [report](../../research/experiments/2026-12-30-sharing.md).
