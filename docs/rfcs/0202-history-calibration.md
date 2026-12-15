# RFC 0202. Calibrate confidence after a failed byte prediction

## Hypothesis

A long match can end in a rare symbol. The next byte may still
share the same prefix as a common symbol. Confidence at a given
bit can depend jointly on recent byte prediction errors, prefix
and the current odds. A last-byte bigram cannot distinguish these
histories. RFC 0192 models word and suffix agreement instead.

Test an online rank-two decomposition of the logit correction
indexed by prefix, history and odds bin. Use the same three indices
for a dense table and an additive model. Freeze the original LEAN12
updates at their uncorrected probabilities in every arm. Compare
complete independent Calgary artifacts first, including framing.
The speed profile loses one comparison out of 126, book2 by 267
bytes to max6. Require improvement over LEAN12 overall and a strict
win on every member against all seven recorded size controls.
A tensor candidate must also beat both classical controls on
total size. Stop on any mismatch. No rank increase.

## Screening protocol

Use the previous byte's number of wrong majority bit predictions,
capped at three, plus four times the active match flag and eight
times the current contiguous depth as history. Start at zero.
Quantize the original logit into 33 bins at intervals of 128,
centered on zero. Add the correction before the probability lookup.
Use integer arithmetic and no side channel. The direct and wrapped
models share these changes. Use isolated builds and disposable
artifacts only. Test a complete round under 1,000,000,000 bytes
per process before selecting any candidate. Preserve raster and
large-input dispatch. Require a further five measured rounds
after warm-up, a 15% time reduction and lower peak RSS in both
directions versus method 5 on the same host. Require exact
restoration and at most 1.25 times AUTO9 bytes on the previous
transfer panel and reserve /usr/bin/strip and /usr/bin/nm.

## Exact screening rules

Let z be the signed mixer logit clamped to ±3072. Use
b = clamp(16 + trunc((z + 64)/128), 0, 32). This is asymmetric
for negative logits. Use original q for error history. Index by
partial byte p including leading one and history h as above.
Use corrected probability for the residual error e, zero or 4096
according to the bit (one or zero respectively) minus that probability.

1. Dense adds D[p,h,b]/256 and increments its entry by e.
2. Additive adds (A[p,b]+B[h,b])/512 and increments both by e.
3. Rank two adds dot(U[p],V[h,b])/65536. For each component
   increment V by e U/256 and U by e V/16777216, using old values.
   Initialize U to (128,128) for even p and (128,−128) otherwise.

All other values start at zero. Clamp U to ±256 and all other
parameters to ±131072. Divide toward zero. Clamp the corrected
logit to ±3072 before lookup. Compare with correction zero.

## Decision

Reject. All arms restored every byte. Rank two saved 311 bytes
overall. Dense saved 447 and additive saved 697. None closed
the book2 gap. Do not increase rank. See the [experiment](../../research/experiments/2026-12-15-calibration.md).
