# RFC 0203. Interpolate calibration on the speed profile

The discrete bins in RFC 0202 can make neighboring predictions
learn unrelated corrections. Test the existing RFC 0176 interpolator
on LEAN12. Its seven tables also exploit the previous byte pair
and recent bit errors. Keep the 12 context keys. This isolates
the cost of adding calibration without the extra AUTO10 fields.
Use the gates and reserved inputs in RFC 0202. Test unchanged
interpolation first. If it passes size but costs too much time,
measure a bounded subset of the existing tables. Keep the large
file path unchanged. Never combine this profile with the 0202
corrections during the test.

## Screen

The full interpolator passes size by at least 211 bytes but
takes 6.466 / 6.350 seconds, close to the previous speed gate.
Test the four local rows (prefix, support, byte, classes) and
the three prefix interaction rows separately. Preserve the 3/4
weight for the mean correction and the same update rate.
Compare with one bounded intermediate retaining prefix, support,
byte and error history. Select the smallest subset meeting all
size comparisons and within 0.15% of full interpolation. Break
ties by artifact total. If none qualifies, repeat the full arm.

## Decision

Retain the three interaction rows for the memory experiment.
The two four-row variants failed on book2. The three-row
prototype uses private CA12 and CW12 labels with option CAL12.
They are confined to the experiment. See the [report](../../research/experiments/2026-12-15-calibration.md).
