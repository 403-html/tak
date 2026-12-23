# RFC 0288. Check the actual bounded dictionary selection

The RFC 0286 pilot zipped the gross savings list with vacant
bytes and then filtered by count. Failed candidates left holes.
RFC 0287's Rust build filtered first and filled all available
slots. Their w1 frames differ. Three of the first 50 candidates
on the full training prefix miss the threshold. Keep the
running full trial identified as backfill and repeat the same
two screens using this frozen rule before interpreting it.
Do not transfer pilot evidence to this build. Preserve the
same limits, cost accounting and size gates as RFCs 0280
and 0287. Record even a failed full run.

## Decision

Keep backfill. It saved another 99 bytes on the three development
windows, 280 on the endpoints and 112 on Calgary compared with
the high pilot. Only backfill ran on full enwik9.
See the [report](../../research/experiments/2026-12-21-collation.md).
