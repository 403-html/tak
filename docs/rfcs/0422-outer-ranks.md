# RFC 0422. Predict the midpoint from the outer ranks

The weighted trees in RFC 0414 changed which questions the
coder asked. Keep DT04's questions. On a four-rank suffix,
can a contrast between the two outer symbols recover information
lost by summing each half? The two middle symbols already
supply boundary features.

Compare one extra input at a time. Local uses the last 256
runs, Pair uses transitions from the previous symbol in the
32768-run window and Age uses the previous occurrence gap.
Use the existing estimators. No side information. All other
decisions receive zero. Use private DL22, DP22 and DA22.

Follow RFC 0414's panels and gates. Require exact restoration,
one decimal GB per process and at least 0.05% saved over
Triple in total with two development wins before transfer.
Require smaller transfer totals and decode time within 10%
on each panel before scaling. Stop on any mismatch.

## Decision

Reject. Local won all three windows but saved just 17 bytes.
Pair saved three and Age saved two. The gate required 473.
See the [measurements](../../research/experiments/2027-01-02-rank.md).
