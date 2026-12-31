# RFC 0410. Separate singleton evidence from prediction

RFC 0409 found higher singleton cost immediately after copy
mixing. Can the observed singleton still help the next rank
prediction? The rank-two process carries the likelihood of
a five-run match across the rank path, length test and next
run. A byte bigram cannot represent that evidence.

Cross two switches on the first length decision. Keep DT04
as both on. Use the ordinary pre-copy forecast for coding but
update the posterior with the original copy likelihood (Learn).
Keep the copy forecast but omit this posterior update (Read).
Disable both (None). Use the matched RFC 0357 gradient with
Learn's evidence and predictions (Gradient). Keep all later
corrections active. Private DL10, DR10, DN10 and DG10.

Use RFC 0408 accounting and panels. Advance Learn only on
strict total wins against all controls, two window wins over
DT04 and at least 50 development bytes saved against DT04.
Require both transfer sums to beat all controls, exact
restoration within 1 GB and repeated median decode time within
10% of DT04 on every panel. Stop before transfer on failure.
Do not infer a full saving from the diagnostic.

## Decision

Keep prediction and feedback. Learn added 43 development bytes,
Read added 29 and None added 46. Stop before transfer.
See the [report](../../research/experiments/2026-12-31-order.md).
