# RFC 0192. Factor the correction for conflicting word and suffix evidence

## 1. Hypothesis

The byte following a word fragment can depend on an earlier word and
a much longer suffix. A digit or punctuation byte can change which
source deserves more weight. A bigram cannot distinguish two identical
last bytes with different prior words or different suffix support.
The current additive rows cannot assign a different correction for
their joint state. Test whether a rank-two tensor train can share
predictor weights between joint states without the cold start of a
full table. This is a linear predictor with a factored coefficient
tensor. Do not change the probability coder or train on future bytes.

## 2. Experiment

Use the RFC 0189 wide features x and calibration. Set g to the bit
shift plus eight times the suffix depth plus 80 times a relationship
code. Use 0 for absent or zero evidence from either source, 1 for
agreement and 2 for disagreement. Compare signs of the longest
supported suffix and the current word with preceding word (key 15).
Let f be the previous byte. Add one correction to the original dot
product. Compare a dense W[g,f,k], separate additive rows and
W[g,f,k] = sum over r of U[g,r] V[r,f,k] / 256, with r in {0,1}.
All variants know g, f and x. Include the unchanged wide control.
No additional data travels with the payload.

Test the 4 MB nested input before the 16 MB input. Require at least
0.5% fewer complete bytes than wide at 4 MB to continue. Require
the factorization to beat both same-information controls before
pursuing a tensor change. Require 1% at 16 MB and retain the RFC
0190 long gate, exact comparison and 1 GiB limit. Transfer checks
must precede promotion. No higher rank or public identifier.

## 3. Integer operations

Use the high-product index and cap of RFC 0189. Use the sign of
the count odds before calibration. Treat missing suffix depth as
zero evidence. Gate g lies in 0 through 239. Read all parameters
before updating. Initialize U[g] to (128, 0), (128, 128) or
(128, −128) in relationship order. Initialize all V to zero.
Use signed 64-bit dot products. Divide toward zero.

    y[r] = dot(V[r,f], x)
    extra = dot(U[g], y) / 256

Add extra before shifting the original sum. Let e be the original
mixer update error after this correction and before calibration.
For each r use the old U and y. Add (e U[g,r] / 256) x[k] / 16384
to V[r,f,k]. Use the RFC 0163 weight clamp. Add e y[r] / 2^32
clamped to ±8 to U[g,r], then clamp U to ±256. The 59 features
have magnitude at most 3072. Thus each y is below 2^36 in
magnitude and the signed intermediates fit.

Dense uses one row per (g,f) with fixed factor 256. Additive uses
two separate rows keyed by g and f with fixed factors 128 each.
Use the same update law on the active rows. The tensor has
480 plus 30,208 signed 32-bit entries. The dense table has
3,624,960. No extra bits describe the weights.

## 4. Decision

Reject. The rank-two tensor used 562 bytes more than wide and 57
more than additive. Dense saved 2,033 bytes, below the required
3,998. Do not infer a representation limit or increase rank.
[Measurements](../../research/experiments/2026-12-14-nested.md)
