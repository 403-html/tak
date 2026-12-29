# RFC 0347. Pack suffix slots and reuse the previous lookup

The unflagged RFC 0343 key uses at most five bytes. The table
stores eight plus alignment padding. Store the low five bytes
in little endian order instead. After predicting from one slot,
cache its address and copy its live entry for the next update.
A miss supplies an empty record with the requested key. Separate
depth banks prevent an intervening update from changing that slot.
Skip unused candidates in rank prediction. Require identical
payloads after normalizing private markers. Aim to halve the
additional peak decoder RSS against Dg58 without a size change.

Also halve and quarter the slot count using one or two fewer
low index bits. Keep the eight observations and verify exact keys
on every lookup. Apply the RFC 0335 gates before advancing any
size change. Compare memory separately from size. No new method
assignment. Stop immediately on any restoration failure.

## Decision

The smaller layout saved 37.5% of the table allocation.
Additional peak decoder RSS fell by less than half. Retain the
full-capacity packed implementation for the transfer diagnostic
only.
See the [measurements](../../research/experiments/2026-12-29-run-context.md).
