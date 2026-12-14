# RFC 0182. Estimate reliability before mixing

## 1. Hypothesis and control

Two contexts with the same counts can have different accuracy. A pure
suffix after one observation may predict less reliably than a pure word
prefix. Estimate zero frequency separately for each predictor and count
pair. Start at its current count estimate. Move 1/32 of the way to each
observed outcome. Supply the learned log odds in place of the pure flag
while retaining the original count odds. Compare against RFC 0181 with
the same final calibration and table cap. No extra inputs or transmitted
parameters are available.

## 2. Screen

Use the three 2 MB direct slices at 100, 500 and 900 million bytes.
Require lower aggregate bytes and exact restoration under 1 GiB.
Advance only improvements to the same 16 MB pilot and 12% gate as
RFC 0181. Keep all probes private. No public method changes.

## 3. Decision

Reject. All three slices grew. RFC 0175 kept the pure sign and
replaced the count odds. Here keep the odds and replace the sign.
Initialize the estimate to 4096 times the inverse at the count odds.
For the empty state emit zero. Otherwise stretch the high bits as
in RFC 0175. After coding add floor((target−estimate+16)/32) with
target zero for one and 2^24 for zero. Give the mixer its own
uncalibrated error as in RFC 0176.
[Results](../../research/experiments/2026-12-14-fields.md)
