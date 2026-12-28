# RFC 0294. Exact counter decay without a threshold branch

RFC 0193 added a large odds table. Test a smaller change first.
For the opposite count v after rescaling, replace the conditional
decay with min(v, 3 + floor(v/2)). Up to five this returns v.
At six the values tie. Above six it returns the decay. Keep the
observed count, rescaling and sequential collision order intact.

Profile base feature extraction, mixed coding and counter updates
on the existing three sorted 2 MB enwik9 windows. Screen the
unchanged RMG0 worker against the minimum rule with one warm-up
and five alternating paired rounds. Require identical payloads,
cmp and at least 3% lower median pooled decode time without a
3% encode regression. If it passes, require a median decode win
on complete Calgary DH01 trials and both enwik9 endpoints under
the same process limit before retaining it. No model change.

## Decision

Reject. Every payload and decoded byte matched. Median pooled
decode time increased from 5.1408 to 5.2688 seconds. Do not
advance to complete-frame tests. See the [report](../../research/experiments/2026-12-28-scratch.md).
