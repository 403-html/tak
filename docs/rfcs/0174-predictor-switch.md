# RFC 0174. Switch between corrections by observed loss

RFC 0172 found varying effects of length inputs. Extra features can
increase gradient noise on dense rank decisions. Train two corrections
on the same prefix and mix their probabilities with bounded posterior
odds. Test whether a simpler predictor can take over during noisy
periods without transmitting any flags. Do not select by file or offset.

Use RMA0 and the same three sorted slices. Test against the direct
length model with alternative specialists. Use one posterior per
decision group. Require 0.1% pooled savings on exact payloads to
proceed and at most 1.25 times baseline size on each of objdump and
tzdata.zi. Keep the 1 GiB limit and require a complete win on enwik9.

## 2. Decoder

Use RMA1 framing, bounds, CRC and errors with magic RMG1 and reset
the following RMG0 predictor per piece. AUTO8 follows AUTO7, replacing
RMA1 by RMG1. The automatic profile needs no model search.

At each decision take the RMA0 inputs, group and binary zero frequency
B. Use the same input for two extra frequency estimates, extending it
with the twelve direct L inputs defined in RFC 0172. Compute L once on
completion of the run, with unsigned 64-bit intermediates. Use zero
for missing history. Use the same logit, initialization, inverse table
and gradient as RMA0. Train one additional row per group to produce G.
Train another row per (group, site geometry) to produce S. Geometry is
the RFC 0157 value g from the current decision, in 0 through 15.
Use separate weight rows but update the shared count tables only once.
All three estimates train with their own errors.

Initialize two unsigned states h and j to 32768 per group. Compute

    mix(w,a,b) = floor((w a + (65536-w) b + 32768) / 65536)
    pair = mix(h,G,B)
    zero frequency = mix(j,pair,S)

Decode the bit with this zero frequency. Define m(a) as a for a zero
or 4096-a for a one. After decoding replace h by H(h,G,B) and j by
H(j,pair,S) where

    H(w,a,b) = 16 + floor(65504 w m(a) / (w m(a) + (65536-w) m(b)))

Use u64 arithmetic. The denominator is positive and the updated
weights remain in 16 through 65520. A symbol stores four L values.
Extra weight storage is 32 × 17 × 64 four-byte integers. No mixing
state or run history travels with the file. This is a classical switch
above the retained model, with no change to the stable CLI.

## 3. Ablations

Compare the plain pair (gate) with a specialist that omits inputs 32
through 39 as well as the twelve L inputs and trains B with divisor 32768 (gate2). For gate4096,
gate8192 and gate65536 vary only the B divisor. For geo_gate or
conf_gate condition G on g or floor(p/256) respectively, where p
is the original uncorrected site input to the final mixer. For share
sum a shared row and an initially zero g row for G, updating both with
divisor 32768. In multi4096 and multi65536 replace S by an independent
B with the indicated divisor. Compare with the full geo3 model above.

## 4. Decision

Retain for maximum-compression research. All eight enwik9 payloads
shrank. The complete file saved 338,278 bytes against RMA1. AUTO8
cleared M2f on both corpora. Calgary used unchanged smaller-file
methods. Both forced transfer files shrank slightly. Keep the existing
decoder paths for earlier streams. The additional predictions cost
CPU time and do not justify a default CLI change.
[Measurements](../../research/experiments/2026-12-13-rank-mass.md)
