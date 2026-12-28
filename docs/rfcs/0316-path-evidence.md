# RFC 0316. Pool directional rates before each rank choice

RFC 0315 saved 619 bytes using the last three rank suffix bits.
RFC 0312 added separate older-symbol predictors. Can one pooled
predictor over both directions help throughout the rank path?

Maintain incoming totals alongside outgoing totals. Track the
remaining count in the live interval for each direction, source
(front or second symbol) and horizon (64 or 32768). Subtract the
excluded front before the first decision. Count the left side in
move-to-front order. Use subtraction for the right side.

Normalize each side count by one plus the source exposure in that
direction. Floor after scaling by 65536. Sum these rates with one
unit of prior per rate per side. Use the existing half log odds.
Compare forward, reverse and pooled rates, then isolate pooling
on suffix bits. Keep all other features. The probe computes both
directions in each arm. It needs no new pair table.

Use the RFC 0314 gates against DH01 with the same panels and limits.
No decoder assignment. Stop on any mismatch. Count every byte.

## Decision

Reject. Mixed saved 891 bytes. Extending to magnitude bits helped,
but the improvement fell 59 bytes short.
See the [report](../../research/experiments/2026-12-28-priors.md).
