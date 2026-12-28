# RFC 0303. Give returns their own outcome

RFC 0300 assumes a common successor histogram for different preceding
symbols within each class. In 1,503,855 eligible sorted triples, 373,624
returned to the earlier symbol. The empirical product of the preceding
and successor marginals within each front and length class predicts
117,369 such returns. A bigram cannot distinguish these triples.

Before updating the successor histogram map s to 256 if s equals u.
At prediction, map the live rank for u to that entry and exclude the
unreachable original u entry from total mass. Keep the RFC 0300 Q24
contraction and integer mass. Use the same rule with pooled singleton
and longer runs as a rank-one control. Both receive identical completed
runs. Compare to DH01, the integer tensor and the joint table. Retain
the RFC 0300 gates. Do not attribute any gain to rank two unless it
beats the pooled control too.

## Diagnostic

Use the control token-encode output and ordinary forward sort. Count
each maximal run once. Starting with the third run form triples u,f,s
and label j = 1 if the run of s has length above one. Within each
(f,j) cell of size N, count earlier symbols A and successors C.
Sum A(x) C(x) / N over symbols x and cells. Repeat with labels pooled.
This is the expected return count under conditional independence,
before smoothing. It is not a prediction from the complete codec.
For the label information column, sum over observed (f,j,s) counts c
the terms c log2(c N_f / (N_fj N_fs)). Divide by total triples.
This in-sample mutual information uses a future label. It cannot
establish achievable savings. The rank predictor already knows the
move-to-front position of the return.

## Decision

Reject. The pooled control saved 69 bytes. Rank two saved 60 bytes,
three bytes worse on each window. See the [report](../../research/experiments/2026-12-28-successors.md).
