# RFC 0339. Predict ranks from exact run suffixes

The move-to-front order loses repetitions. For example, the run
sequences A B A C and B A C end with the same three front
symbols. Their successors may differ. Test a bounded classical
reference before considering factorizing this dependency.

Keep the most recent eight successors for each suffix of two,
three and four completed run symbols. Use one direct-mapped bank
of 65536 slots per length. Compare all suffix bytes on lookup.
A collision on insert discards the old record. Track only runs
that have actually occurred. At each rank decision count eligible
successors in the live interval and its left half. Use RFC 0171's
half-count odds and half stretch. Add three inputs. Keep unused
inputs zero. Compare length two alone, three and four alone, and
all lengths. Exclude the current run until completion.

Charge the same bounded buffers in every arm. Store ranks by
looking up each successor in the inverse move-to-front order.
Apply RFC 0335 gates. Require a win over the two-run arm to
attribute a gain to a longer dependency. Reset at piece boundaries.

## Decision

Use union for follow-up screens only. It saved 450 of the
required 948 bytes.
See the [measurements](../../research/experiments/2026-12-29-memory.md).
