# RFC 0187. Combine bracket scope with phrase prediction

## 1. Hypothesis

Stack missed the 16 MB threshold by 1,236 bytes. RFC 0186 showed
that word history still helped when the mixer already knew the
record position. Replace the latest delimiter in the last four
keys of both with the RFC 0185 stack top. Compare with stack,
both and the calibrated control. Extra inputs raise the effective
step size when votes agree. Test the original divisor 16384 and
double that divisor. Include stack with the doubled divisor.

## 2. Conditions

Keep the RFC 0186 split and costs. Require a smaller aggregate than
stack and both on the three slices. Advance only the smallest passing
arm to 16 MB. Require at most 3,095,870 bytes there, exact restoration
and less than 1 GiB per process. Check transfer against g on the same
two non-Wikipedia files before testing any larger extent. Never use
their scores to tune the mix. No format change.

## 3. Screen decision

Scope at 16384 saved 2,389 bytes over stack and 2,728 over both.
Doubling the divisor increased the size for both scope and stack.
Advance scope at 16384 only.
[Results](../../research/experiments/2026-12-14-fields.md)
