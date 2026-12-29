# RFC 0352. Isolate the five-symbol bank

RFC 0351 associated much of the development saving with decisions
where five symbols matched. Such decisions may benefit equally
from shorter matches. Compare RFC 0343 plain against depths 3/4,
5 alone, 5/6/7 and 3 through 8. Use the same banks for rank and
singleton prediction. Keep eight observations and 65,536 slots
per depth. Mask the previous eight bytes without shifting by 64.
Allocate at most six tables of 24-byte entries per worker.

Use the RFC 0335 complete-stream gates against compact Dg58.
Require the extended arms to beat plain before crediting depth.
Require 948 bytes saved, two development wins, exact restoration
and at most 25% extra pooled decode time before transfer. Advance
only the smallest eligible arm. Keep a decimal GB per process,
one worker, no search and private identifiers throughout.

## Decision

Keep the six depths for research only. They saved 785 bytes on
development. Depth five alone saved 302.
See the [report](../../research/experiments/2026-12-29-support.md).
