# RFC 0384. Isolate admission on the third sorted piece

The third piece accounts for 5,333 of the 6,385 additional bytes
in De98. Does waiting for a repeat and using the fallback explain
at least half that penalty? Compare extendedcopy and widecopy
from RFC 0381. They have identical table capacities and differ
only in these two linked decisions.

Use bytes 250,000,000 through 374,999,999 of the sorted column.
Reproduce the De98 payload exactly. Require exact recovery of
all 125,000,000 bytes by both decoders. Use one worker per arm
and 480 MB per process. Report times and peak RSS. If widecopy
saves at least 2,667 bytes, isolate the two decisions next.
Otherwise prioritize table allocation. This is a retrospective
component diagnostic. Neither payload is a standalone stream.
Do not select a method or change the full record from this test.

## Decision

Reject the hypothesis. Widecopy added 615 bytes. Both decoders
restored the piece exactly. Test table allocation next.
See the [measurements](../../research/experiments/2026-12-30-admission.md).
