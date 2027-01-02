# RFC 0424. Mask digits before population counting

RFC 0423 Full counts 15 words and then gates each sum. The
sixteenth word cannot precede the target. Does processing
all 16 as two equal groups of eight instead help the compiler?
Can a single count cover two words?

Keep the same partial word. Compare sixteen gated counts
(Even) with gating each hit mask before counting (Mask).
For Fold, shift the second group of eight masked results
left one bit and OR with the first before counting. Each hit
occupies an even bit. The two sets are disjoint and no bit
can overflow. Six and 40 words use the original loop.
Keep dense pages and markers unchanged.

Repeat RFC 0423 against dense and Full. Require at least 5%
lower prefix median time than both, exact restoration, and
Calgary total within 10% of dense. Send the fastest qualifier
or the retained RFC 0423 winner to a 64 MiB disjoint check
at offset 256 MiB with the same warm-up and five repetitions.
Require 5% over fresh dense there. Limit all inverse processes
to 960 MB. Keep any winner opt-in pending full validation.

## Decision

Reject Even, Mask and Fold. Full remained fastest on the
prefix. Mask led on Calgary in a single pass. Advance Full
to the disjoint check under RFC 0423.
See the [report](../../research/experiments/2027-01-02-rank.md).
