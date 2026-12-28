# RFC 0300. Predict the next symbol through its unknown run length

## Hypothesis

After block sorting, a repeated suffix neighborhood may favor a long
successor run. For each front symbol f, the successor distribution may
depend jointly on the preceding distinct run symbol u and the current
run length bucket b. A bigram sees only f. Test whether a nonnegative
rank-two tensor can share sparse observations across u and b.

## Controls and gates

Use the previous DH01 encoder as control. Give the classical table and
tensor exactly the same completed runs, including whether the next run
had length one or more than one. Predict before observing that label.
Use one extra rank feature and otherwise identical models. No new public
format. Compare complete bytes including all headers, exact restoration,
encode and decode times and peak RSS under the decimal GB limit.

Require 0.1% pooled savings on the three RFC 0298 development windows
and two wins. A tensor claim additionally requires beating the classical
table. Advance only the smallest qualifying arm to both endpoints and
Calgary. Require both endpoints and Calgary total to shrink, no file over
1.25 times control and no more than 25% extra pooled decode time before
full enwik9. Stop on any mismatch. No rank sweep.

## Precision check

The first tensor contraction retained twelve fractional mass bits.
The joint table used integer mass. The half-count in interval odds
therefore had different relative strength. Before attributing differences
to factorization, also shift the tensor sum by 24 instead of 12 and
repeat the joint arm at 4096 times its original mass. Compare both
matched pairs. Apply the original gates without relaxing them.

## Model

Use b = min(3, floor(log2(current run length))). After two runs, collect
one observation when the successor s completes. The joint control
stores counts by (f,u,b,s), summing the two possible length labels.
Halve the row before overflowing a u16. In the tensor, for each f
and label j, store counts A(u), B(b), C(s) and total N. The label is
zero for a singleton successor and one otherwise. Use this factorization
of the three-way count tensor for each f before integer rounding.

    T(u,b,s) = sum_j (A_j(u)+1) (B_j(b)+1) C_j(s) / ((N_j+4)(N_j+1))

Compute each coefficient of C in unsigned Q24 by flooring. Contract
against C summed over the left and live rank intervals separately.
Shift each result right by 12 or 24 as specified above. For left mass
L and remaining mass R feed half the existing log odds table value at
floor((4096 L + 2048)/(R + 1)) into one appended coordinate. Use zero
before two completed runs and on length bits. Reset each piece.
The label never comes from lookahead. Both models receive the same
runs. The table marginalizes the label without sharing across rows.

## Decision

Reject. The best table saved 98 bytes. The best tensor saved 51.
See the [screen and patches](../../research/experiments/2026-12-28-successors.md).
