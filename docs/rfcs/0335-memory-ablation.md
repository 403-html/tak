# RFC 0335. Separate the two geometry memories

Dg58 stores two weights for each decision group and geometry.
The inner mixture combines two general estimates. The outer one
chooses between that mixture and a geometry specialist. Does
remembering the inner weight help even though neither estimate
is geometry specific?

Compare Dg58 with restoring only the inner weight, only the outer
weight, or neither. When disabled use the current group weight.
Do not alter training, rounding, saturation or the 128-count rule.
Keep the gradient at both levels even with neither cache.

Use the three RFC 0325 development windows with complete streams.
Require at least 948 bytes saved against Dg58, two wins, exact
restoration and at most 25% extra pooled decode time. Only advance
the smallest passing arm. Require each enwik9 endpoint and Calgary
in aggregate to shrink, no file over 1.25 times control and at
most 25% extra pooled transfer decode time. Use one worker and
1 GB per process. Stop on any mismatch. Private markers only.

## Decision

Keep both weights. Removing the inner memory cost 29 bytes and
removing the outer cost 484.
See the [measurements](../../research/experiments/2026-12-29-memory.md).
