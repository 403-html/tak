# RFC 0326. Limit the lifetime of conditional rank counts

The eight conditional rank histograms mix observations from the
whole sorted piece. Repeated context keys can cross unrelated
suffix neighborhoods. Test forgetting separately from widening
the source set. Keep the four-source control and pair windows.

Before inserting into a row with total 256, 4096 or 65535, divide
each count by two rounding down and recompute its total. Keep the
row sum in u32 and the counts in u16. Counts cannot exceed the
threshold after insertion. Round down to permit singletons to
expire. This saves 8912896 bytes of allocated counters per worker.
The largest limit tests near-lifetime retention on small files.

Use RFC 0325 gates. Do not select for size on a memory result.
Keep the existing per-piece reset and count the complete stream.

## Decision

Reject for size. Halving at 256 saved 430 bytes. Test shorter histories.
See the [report](../../research/experiments/2026-12-29-history.md).
