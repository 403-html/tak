# RFC 0393. Calibrate copy odds from previous rank errors

RFC 0392 found opposite rank residuals when the three-run vote
agreed and disagreed with the five-run copy. Can an integer
first-order log-odds correction use this difference without
changing the rank-two state? Keep the original posterior and
training updates. Change only the probability sent to the coder.
Skip neutral, absent and singleton decisions in every arm.

Use q for the original probability of copying in units of 1/4096.
Accumulate E = sum(4096 hit − q), V = 2^34 + sum(q(4096 − q)).
Before updating, add E q(4096 − q) / V to q. Limit E/V to
±1/16384 and truncate signed division toward zero. The initial
variance represents 4,096 fair decisions. This is a linearized
logistic intercept with shrinkage. Split keeps independent
cells. Contrast pools both with a negative sign on opposition
for both accumulation and prediction. Pooled ignores the sign.
Halve both sums if V reaches 2^49 or absolute E reaches 2^38.
All arms see exactly the same decisions and original estimates.

Use private DS93, DC93 and DP93 markers subject to uniqueness
checks. One worker, 1 GB per process and RFC 0390 complete
streams. Require the best split or contrast arm to beat both
pooled and Dt90 on development total and Dt90 on two windows.
Then require smaller endpoint and Calgary sums against Dt90
and pooled. Use exact restoration, no search and at most
10% extra median decode time on five alternating repeats
before full validation. Reject any failed gate. No stable
identifier or change to the tensor model.

## Decision

Advance Split. All three size sums beat both controls. All
median times passed. See the [measurements](../../research/experiments/2026-12-30-calibration.md).
