# RFC 0397. How quickly should the correction learn?

RFC 0396 initializes each probability bin with as much variance
as 4,096 fair decisions. Rare events contribute less variance
per observation. Some bins may stay near zero correction over
an entire file. A smaller prior can learn sooner at the cost of
larger early errors.

Change only the second correction. Test priors equivalent to
256 (Medium) and 16 (Quick) fair decisions. Cross each with
the RFC 0396 uniform bins and a symmetric geometric grid.
For q in 1 through 4,095 let u = min(q, 4,096 − q).
Use j = clamp(floor(log2(u)) − 3, 0, 7).
Index j for q below 2,048 and 15 − j otherwise. This gives
more resolution near certain outcomes. Use the same grid
with the original prior (Tail). Name the geometric medium
and quick builds Edge and Fast. Use DM97, DQ97, DT97, DE97
and DF97. Preserve all limits and the original copy correction.

Freeze the smallest arm that beats Bins on two windows and
in total. Require complete endpoint and Calgary sums below
both Bins and DS93. Require the RFC 0395 time and exactness
gates against DS93 before full validation. If no arm passes,
keep the RFC 0396 result. No stable stream assignment.

## Decision

Reject Quick under the timing rule. It won all size comparisons
but median development decode time grew 15.55%. Keep Bins for
the full trial. See the [report](../../research/experiments/2026-12-31-support.md).
