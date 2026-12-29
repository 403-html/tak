# RFC 0328. Expire conditional observations by elapsed runs

Row halving keeps stale observations for rarely visited histories.
Test a common clock over 1024, 4096 or 16384 completed runs.
Frequent contexts then have more support than rare contexts.
Keep four sources, the same eight keys, rank mixer and resets.

Store the eight pre-update row indices per run as u16 in a circular
queue. Before inserting a new observation subtract the oldest
symbol from its original eight rows if full. Read the symbol from
the existing ring before overwrite. Use u16 counts because each
row receives at most one update per run and the horizon is bounded.
All keys are below 17408. New queue storage is 16 bytes per run.

Use the RFC 0325 gates versus packed. Count expiry work at both
encode and decode. Use separate private identifiers. Terminate
the trial on any underflow, overflow or reconstruction error.

## Decision

Reject. The longest queue saved 497 bytes.
See the [report](../../research/experiments/2026-12-29-history.md).
