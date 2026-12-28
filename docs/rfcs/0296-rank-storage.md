# RFC 0296. Store only reachable rank contexts

The first four conditional histories have one byte of context.
The last four have twelve bits. The current representation
allocates twelve bits for all eight. Store each history as a
separate range of consecutive 256-counter rows. Check whether
the smaller stride helps when scanning many possible symbols.

Compare the parent, a full transpose and a compact transpose.
Keep separate zero contexts on the first observation. Require
identical payloads, complete streams, exact restoration, at least
40% less allocated conditional storage and no median time
regression above 3% in either direction. Use the RFC 0294
three-window worker protocol with a warm-up and five rounds.
Check all Calgary files and both enwik9 endpoints before
acceptance. Compare full DH01 entropy decode under the same
two-worker budget if the compact build passes. No format change.

## Decision

Keep the compact key ranges. Reject the full transpose and the
array allocation. The latter saved time but raised decoder peak
RSS on the sparse window from 29,508 to 38,268 KiB. Advance
only the [flat implementation](0297-flat-histograms.md) to full
validation. See the [measurements](../../research/experiments/2026-12-28-rank-storage.md).
