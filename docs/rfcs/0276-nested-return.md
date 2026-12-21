# RFC 0276. Return memory at both mixture levels

RFC 0271's return update and RFC 0274's blended recurrence
each reduced bytes on all three slices. Does retaining the
inner mixture on geometry changes also help? Test inner only,
both levels and both with recurrence. Compare rank-two
posterior and gradient updates with identical evidence.
The dependency is the expert error sequence between visits
to a geometry, separately for both expert pairs.

Freeze the half carry from RFC 0271. Require a pooled saving
of 0.1% over RMG0 and a win over the best individual input
change. Only credit posterior updates for a strict matched
win. Use the same exactness, transfer and resource rules as
RFC 0271. No further rank increases or weight sweeps.

## Decision

Reject. The combined gradient saved 918 bytes and beat the
combined posterior by 88. Both missed the gate. The recurrence
term changes the expert estimates, so the fixed-expert bound does
not apply to that term.
See the [report](../../research/experiments/2026-12-21-regime.md).
