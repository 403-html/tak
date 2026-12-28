# RFC 0323. Skip rank-only inputs on run lengths

Each of the three Df49 experts scores 20 interval features and
one neighborhood feature even on length decisions. All 21 entries
are then zero. Move them to the end of each vector. Compare this
permutation alone with skipping the resulting tail on length bits.
Use RFC 0320 fast as the control to isolate arithmetic from layout.

The first weight stays in place. All other weights start at zero.
Permuting inputs and their weights together preserves the dot
product. The absolute score fits i64 even with 65 terms at the
weight bound 262144 and full i32 inputs. Training is componentwise.
Adding zero to an already clamped weight leaves it unchanged.

Use RFC 0322's ordered rounds, inputs and exact checks. Require
5% lower pooled median decode time than fast and at most 3% more
encode time. Only advance the fastest passing arm to the endpoint
and Calgary complete streams. Check the original Df49 digests.
No new model state, search or stream revision.

## Decision

Reject both. Layout alone added 5.0% to median decode time and
skipping zero inputs added 9.3% over fast.
See the [report](../../research/experiments/2026-12-28-paired.md).
