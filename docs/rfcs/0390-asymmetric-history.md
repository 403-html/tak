# RFC 0390. Which short history should grow?

Dd86 lost 1,386 bytes on the third sorted piece to Dp78.
A four-run key has more possible values than a three-run key.
Does allocating the same extra memory to the four-run bank
save more bytes? Freeze deep's copy predictor, long history,
admission rule, tensor rank and coder. Expand one short bank
from 1,536 to 16,384 entries. Each arm adds 193,024 bytes.

Use the RFC 0385 piece and procedure. Compare both payloads
with 19,991,062 bytes. Require exact restoration. Take the
smaller to complete pilots if it saves at least 682 bytes
and stays within 25% of the matched deep decode time of
173.484 seconds. The size threshold would cover the full
deficit only if other pieces did not change. Check that
assumption separately. Use private Dt90 and Df90 streams.
Require the RFC 0388 size, timing and memory checks against
dense before full validation. No stable format changes.

## Decision

Reject the four-run preference. Threebank saved 1,438 bytes
and fourbank saved 766. Threebank passed all three complete
pilot comparisons. Advance to RFC 0391. See the
[report](../../research/experiments/2026-12-30-asymmetric.md).
