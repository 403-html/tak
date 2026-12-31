# RFC 0395. Does support change the copy residual?

An agreement from one matching successor may need a different
correction from an agreement backed by several. Test this on
the same rank decisions as DS93. Keep the two vote directions
and split each calibration cell in two. Compare four or more
eligible three-run successors against fewer (History), and
copy probability at least 3/4 against lower (Confidence).
Alternate between the two cells within each direction as a
capacity control (Alternate). Use the same initialization,
features, training and prior as DS93. Keep the tensor fixed.

Use DH95, DC95 and DA95 private builds. Follow RFC 0393 on the
three development windows with DS93 as reference. Choose only
the smaller of History and Confidence if it beats both DS93 and
Alternate in total and DS93 on two windows. Require both transfer
sums to beat both controls before repeating the fused comparison
against DS93. Require exact recovery and at most 10% median
decode time growth on each panel. Use one worker and 1 GB per
process. Reject on any failure. No stable identifier.

## Decision

Reject all three. History tied DS93 on each window. Confidence
added one byte and Alternate added two. Stop before transfer.
See the [report](../../research/experiments/2026-12-31-support.md).
