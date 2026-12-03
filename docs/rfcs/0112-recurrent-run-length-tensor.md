# RFC 0112. Condition run length on the previous occurrence of its symbol

Two equal BWT run bytes with the same preceding run can have different
length distributions when their last occurrences had different lengths.
Test this non-adjacent dependency on the first three unary magnitude bits
of run length. Use TCF2 for ranks. Give each tested length bit its own
RFC 0108 estimator. Use left index 16 times the current byte's low six
bits plus four times its last occurrence's capped log length plus the
preceding run's capped log length. Cap both at three. Use the low six
bits of the preceding distinct byte for the right index (move-to-front
slot one after the move). Initialize remembered log lengths to zero.
Store the actual current run log after decoding the full length.

TLA2 uses only the additive estimator. TLT2 combines the additive and
rank-four tensor estimators with the RFC 0109 posterior. Average each
expert's predicted frequency with the ordinary TCF2 length frequency,
rounding down, before coding and updating posterior weights. Use the
original expert priors for its bias and factor updates. All state resets
per block. TCF2 framing and remaining decisions apply.

Require lower pooled sizes against TLA2 and TCF2 on the Calgary, enwik9
window and three-file Silesia screens from RFC 0110. If passed, validate
on x-ray and xml plus full enwik9, with exact comparisons and under
1 GiB peak decoder RSS. These two Silesia files also evaluated RFC 0111.

For a cumulative ablation record TLB0 alongside a passing TLT2 on full
enwik9 and the transfer inputs. This disables the learned rank-return
interaction (TBA8), both class-conditioned ratios (TCB2), and the learned
length interactions (TLA2). All three classical predictors stay active.
Differences against TLB0 include interactions among these changes.

For a passing result, measure the all-additive and full tensor profiles
on Silesia xml on an otherwise idle benchmark allocation. Warm up each
once. Alternate profile order across five measured pairs. Include the
wrapper and byte comparison, and record individual times and RSS.

## Decision

Retain TLT2 for research. The complete enwik9 artifact used 190,823,588 bytes and restored the source exactly. Its length tensor saved 6,535 bytes over TLA2.

[Measurements](../../research/experiments/2026-12-02-rank-choice-tensor.md)
