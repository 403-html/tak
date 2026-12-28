# RFC 0305. Exact reciprocals for byte counter pairs

RFC 0193's 128 KiB log table lost on a complete stream. Test a
smaller table on the 18 hashed counter pairs used by the run mixer.
Let n = 4096a + 1024 and d = a + b + 1 for byte counts a,b.
For each d in 1..511 store ceil(2^32 / d) as u64. Multiply by n
and shift right 32. The excess over n/d before truncation is less
than n/2^32, below 1/d because n d < 2^29. The quotient is exact
including multiples. Check all 65,536 pairs. Retain the original
log table and update order.

Compare the parent, reciprocal table and RFC 0193 odds table on
the existing three sorted 2 MB slices. Require every payload hash
and decoded byte to match. Use a warm-up and five measured rounds.
Require a 2% median pooled decode time reduction without a 3% encode
regression. Test the fastest passing decoder on complete DH01 streams
on the existing enwik9 windows, both endpoints and Calgary. Require
lower pooled median decode time and no panel above 1.03 times parent
on either clock. Keep all process budgets below or equal to 1 GB.
No new model or stream version.

## Decision

Reject the smaller reciprocal table. Retain the RFC 0193 log odds
table for the research run mixer. Use key a + 256b and store signed
16-bit log odds at floor(n / d). Compute exactly the same table
lookup with integer division in the exhaustive test. All entries fit.
Do not reorder updates or widen the counter pairs. The repeat includes
startup and sorter cost. The complete median decode total fell 5.8%.
No conclusion for other routes or workloads.
See the [report](../../research/experiments/2026-12-28-decisions.md).
