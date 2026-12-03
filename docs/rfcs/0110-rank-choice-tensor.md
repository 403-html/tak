# RFC 0110. Predict the last rank bit from its two candidate symbols

At the last binary rank decision the decoder knows the two possible
move-to-front symbols. Their relative likelihood may depend on the pair
of previous distinct run bytes. A model keyed only by adjacent bytes
cannot distinguish these histories. Fit the relative score of the
two candidates directly. Use a rank-four dot product between a vector
for the ordered history pair and a vector for each candidate. Contrast
the candidate vectors before contraction. This tensor train separates
the candidate axis from the joint history. Compare against identical
updates with only additive front/candidate and older/candidate scores.
Both profiles retain RFC 0109 for the first magnitude decision.

Use complete artifacts for the RFC 0109 Calgary set, its two enwik9
windows, and Silesia dickens, nci and mozilla. Require smaller pooled
size than TBM9 and the new additive ablation on each group. If passed,
verify full enwik9 and Silesia x-ray and xml as independent transfer
inputs. Require byte comparison and less than 1 GiB peak decoder RSS.

## Decoder and outcome

TCA1 and TCT1 follow the TBM9 framing and magnitude decisions. At the
last residual bit, double the current binary prefix for the left rank.
Add one for the right rank. Subtract one from both on the first run,
clamp each to 255 and look them up in the move-to-front order.

For candidate c, sum signed bias tables F[front,c] and O[older,c],
initially zero. TCT1 adds the four-component history and candidate
dot product. Compute the difference of the two dot products before
dividing by 64. Use the RFC 0108 initialization for the candidate
vectors and zero for the history vectors. Add the left minus right
correction to the ordinary residual frequency and clamp to [1,4095].
Code the bit and update the ordinary residual frequency as in TBR4.

Use error e equal to 4096 minus the predicted zero frequency on a zero,
or its negation on a one. For distinct candidates add e/64 and e/128
to the left candidate's front and older biases and subtract the same
from the right candidate's biases. Clamp to [-2048,2048]. In TCT1 add
e times the old left minus right vector divided by 32768 to the
history vector. Add e times the old history vector divided by 32768
to the left vector and subtract it from the right vector. Clamp each
element to [-256,256]. Skip these updates for identical candidates.
All signed divisions truncate toward zero. Reset all tables per block.

Close TCT1. It added bytes over TCA1 on each pooled screen. Keep TCA1
as the control for RFC 0111. [Measurements](../../research/experiments/2026-12-02-rank-choice-tensor.md)
