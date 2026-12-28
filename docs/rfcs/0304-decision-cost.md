# RFC 0304. Locate full-column coding costs

Measure all eight DH01 pieces before choosing another model.
Record the final frequency of each observed outcome by switch group.
Sum log2(4096 / frequency) after decoding. Report rank level, rank
suffix, length level and length suffix groups. Require restored bytes,
both CRCs, sorted SHA-256 and under eight bytes per piece of absolute
difference between ideal cost and actual payload including
arithmetic termination (report the full unadjusted differences).
Distinguish the most expensive decision from avoidable loss.
Preserve the 1 GB process budget and measure profiling overhead.

## Accounting and decision

Retain the opt-in diagnostic. Build the standalone runner with
--cfg decision_cost. For each rank-switch instance emit 32 stderr
lines after the last bit. Fields are group number, number of decisions
and ideal bits. Aggregate a histogram of observed frequencies 1..4095
with u32 counters. The 125 million byte limit bounds the number of
rank bits by 16 times the length and the number of length bits by
twice the length. Floating point is confined to the final report.

Groups 0..7 are rank magnitude by level. Groups 8..15 are rank suffix
by remaining shift. Groups 16..23 are length magnitude by level.
Groups 24..31 are length suffix by low prefix byte. Cap the index
within each set at seven. The last set can include wrapped prefixes.
Repeat with one stderr file per worker. No new stream fields.

The largest absolute discrepancy was below one byte. Full cmp and
both digests passed. See the [measurements](../../research/experiments/2026-12-28-decisions.md).
