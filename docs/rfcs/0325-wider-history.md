# RFC 0325. Measure diminishing returns of older distinct symbols

RFC 0319 saved a further 76 bytes with four sources instead of
three. The packed reader makes extra lookups cheaper. Compare six,
eight and sixteen sources with four. Preserve priors, horizons,
feature count and every other Df49 choice. Each source adds four
live counts and scales. The work per interval grows linearly.

Require 949 fewer bytes than the 948077-byte Df49 control over
the existing three 2 MB development windows, wins on two windows
and at most 25% more pooled decode time. Only test the smallest
passing arm on both endpoints and Calgary. Require each endpoint
and Calgary in aggregate to shrink, no file over 1.25 times control,
and at most 25% extra pooled transfer decode time. Use complete
artifacts, exact restoration, one worker and 1 GB per process.
No public method assignment.

## Decision

Reject. Every wider model increased pooled size.
See the [report](../../research/experiments/2026-12-29-history.md).
