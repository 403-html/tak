# RFC 0258. Scale the mixer inputs in place

NLIGHT narrowly missed the RFC 0255 time thresholds on Calgary.
The native Rust 1.85 build calls an array conversion routine on
every bit. Its generated code multiplies individual coordinates.
After computing the dot product, overwrite the spent input
vector with the gradient. Choose the shift before the loop.
For a negative product add the divisor minus one before shifting
right. This implements the same signed division toward zero.
The absolute product is at most 4095 times 3072.

Test the two cache profiles with the same one-worker settings,
files, byte guards, five measured repetitions and method 5 control.
Require identical frames, lower total median encode and decode
times than before on each corpus and the original twofold target.
Keep only the smallest qualifying profile for recommendation.
No new model or identifier. Preserve original measurements.

## Decision

Keep in-place scaling. Both profiles reproduced their earlier
frames. Both cleared the time gate in the second comparison.
NCACHE was smaller on each corpus. Timing differences between
series also include host variation. See the [five-round results](../../research/experiments/2026-12-19-cache.md).
