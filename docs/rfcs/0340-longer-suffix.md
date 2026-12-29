# RFC 0340. Reuse longer exact histories

RFC 0339 showed that the longer histories contributed most of
the saving. Test whether deeper matches help further, holding
the number of banks at three. Compare depths (2,3,4), (3,4,5),
(4,6,8) and (2,4,8). Require the first set to reproduce the
union payload after normalizing markers. Retain the same recent
eight observations, three inputs, slot count and update order.

Store exact u64 suffix keys and use the high 16 bits of the
multiplicative hash. Preserve the old u32 hash through depth
four. Keep the inverse order and update just the moved prefix
instead of rescanning 256 symbols. Counters start at zero and
the order starts as the identity. Follow RFC 0335 gates and
require a win over union. No rank or format assignment.

## Decision

Keep depths 3/4/5 as a research control. They saved 536 bytes.
The inverse lookup passed the normalized digest comparison.
See the [measurements](../../research/experiments/2026-12-29-memory.md).
