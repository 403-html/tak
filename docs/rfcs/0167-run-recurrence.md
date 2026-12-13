# RFC 0167. Run recurrence features

## Hypothesis

A sorted run can be short because it alternates with one other byte or
because many symbols are competing. Test whether the previous lengths
and recurrence gaps of the first three symbols and the last two run
levels predict the distinction better than LMJ3. Keep the existing joint
predictor, 12-input control, resets and framing fixed for comparison.

## Screen

Use the RFC 0166 windows and linker/schema checks. Try extra count keys
and separately expose the sign of one-sided counts as mixer inputs.
Test the combination. Advance the smallest pooled window result with
at least 0.1% savings, exact restoration, and no more than 1.25 times
the control size on any transfer input. Validate the selected model
on separate inputs before enwik9. Keep complete artifact accounting,
one thread and the 1 GiB process limit. Reject any byte mismatch.

## Trials and decision

Use RFC 0157 notation. Let t be the third symbol in the current order,
age(s) the level of one plus the time since s, and size(s) the level of
one plus its last length. Add six keys in order, 16l+g, 16gap+g,
32size(o)+l, 32age(t)+old, 256(h mod 64)+f and 16h+g.
Keep the hash stride 16. In the sign trial append a feature per key
after all count features, equal to 256 times the indicator for a zero
one-count minus 256 times the indicator for a zero zero-count.
Initialize extra weights to zero. Test keys, signs and both.

Reject all three. Combining both saved 620 bytes on the windows
and 96 bytes on the linker and schema pair. The windows missed the gate.
[Measurements](../../research/experiments/2026-12-13-rank-boundaries.md)
