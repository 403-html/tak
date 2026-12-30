# RFC 0379. Admit recurring five-run contexts

Farbank stores eight successors even when only one has been
observed. Does preventing one-off contexts from evicting
repeated ones reduce coding cost? Keep the 310,272-byte
allocation, exact tags, chain, replacement order and short
histories. Update the copy lookup on every eligible run.
On a five-run histogram miss insert only if the previous
forecast was present. Seed the row with that observation
before recording the new one. Continue updating a resident
row even if the forecast expired.

Cross this admission policy with a one-observation histogram
fallback on a miss when a copy exists. The fallback changes
only the mixer input. Never insert at lookup. The admission
decision uses the previous lookup before the current update.
Use farbank, fallback alone, admission alone and both. No
additional persistent table or transmitted parameter.

Use RFC 0376 complete pilot streams, one worker and 1 GB per
process. Require identical farbank hashes and exact restoration
on the three development windows, both endpoints and Calgary.
Measure marginal effects. Keep admission as a size change only
if it saves bytes on all three sums relative to the corresponding
control and pooled decode time stays within 10% per panel.
Otherwise test reducing storage if development growth is within
0.02%. These panels are preliminary.

## Decision

Reject for size under the timing rule. The combined arm saved 38 development bytes but endpoint decode time grew by 14.8%.
See the [measurements](../../research/experiments/2026-12-30-admission.md).
