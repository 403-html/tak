# RFC 0274. Weight the whole rank interval by recurrence

RFC 0171 exposes ages at two boundary symbols. The rest of
the symbols in each half can have very different recurrence
rates even at equal recent frequency. Test a new distribution
on live ranks. Score each symbol from the spacing between its
previous visits. Compare against just age and just the span
of the last four visits. Freeze the existing RMG0 switch and
all other features. No learned table or side information.

Use RFC 0271 input order, limits and cost accounting. Require
0.1% pooled savings over RMG0. Advance only the smallest
qualifying variant. Require both the w pool and z1 to improve
before any complete stream. Preserve the Calgary route.

## Decision

Reject. Combining age and span saved 244 bytes. Neither alone
improved the total.
See the [report](../../research/experiments/2026-12-21-regime.md).
