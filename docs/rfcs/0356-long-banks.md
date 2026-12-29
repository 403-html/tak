# RFC 0356. Separate repeated histories through sixteen runs

RFC 0353 saved another 89 bytes when the longest match controlled
input strength. Does separating longer contexts into their own
banks help more? Preserve the first three depths. Test 3/4/5/6/10/16,
3/4/5/8/12/16 and the full 3 through 8 plus 10, 12 and 16.
Require improvement over RFC 0352 extended and the RFC 0352 gates.

Use u128 for the rolling key. For depths above eight fold the
upper half into the lower half by XOR after rotating the upper
half left by 23. Use the same u64 slot multiplier and still
compare all key bytes. Reduce allocation to 32,768 slots per
bank by dropping the lowest index bit in each arm. Include a
3 through 8 control with the same allocation and full keys.
At most nine banks of 32-byte entries. No transmitted fields.

## Decision

Reject. Nine banks saved 786 bytes. That beat the original six by
only one byte and exceeded the time limit.
See the [report](../../research/experiments/2026-12-29-support.md).
