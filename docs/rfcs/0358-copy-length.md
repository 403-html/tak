# RFC 0358. Continue the copy through the length path

RFC 0354 saved another 55 bytes by including singleton decisions
after a successful rank prediction. If a sequence repeats, the
remaining length bits may share this state too. A bigram cannot
represent the sequence of rank and length likelihoods for a
specific five-symbol recurrence.

Keep the original transition and emissions. Remember the most
recent successor length in each depth-five slot. At most
125 million bytes fit in a piece, so a u32 suffices. Charge
262,144 bytes per worker. On a matching successor predict the
length magnitude through its terminator. Stop at a mismatch.
Also test continuing into its binary suffix from the most
significant remaining bit. Stop on any mismatch or at the end
of the stored bits. Reset each run. Keep cold predictions for
uncovered bits. Compare the full path with the same gradient
and reset controls as RFC 0354.

Apply RFC 0352 gates and require improvement over coupled.
Credit the full chain only for a win over both matched controls.
No new transmitted fields.

## Decision

Reject. Magnitude saved 921 bytes. The entire length path saved
925, seven more than coupled. Both missed the required 948.
See the [report](../../research/experiments/2026-12-29-support.md).
