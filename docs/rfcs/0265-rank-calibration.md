# RFC 0265. Calibrate sorted decisions by recent errors

The same estimated probability can have different accuracy
inside a long cluster and near a boundary in the sorted column.
Group RMG0 decisions by site, history of prediction errors
and front symbol. Test three interpolated frequency tables on
the existing s1, s5 and s9 enwik9 windows from RFC 0171.
Compare a lighter correction and no correction. Require at
least 0.1% fewer pooled payload bytes, exact cmp and lower
pooled size on w1, w5 and w9 before any full stream run.
Keep z1 for transfer. Check all Calgary members separately.
Do not promote a slice result to a checkpoint. Preserve a
decimal GB address budget. No new corpus or stable method.

## Decision

Reject both corrections. The heavy correction added 2,719
payload bytes. The lighter one saved 562 of the 1,509 needed
to continue. Stop before transfer and complete coding.
No method assignment or decoder change.
See the [measurements and configurations](../../research/experiments/2026-12-20-tiny.md).
