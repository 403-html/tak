# RFC 0357. Separate copy onset from persistence

The RFC 0354 posterior saved 918 development bytes. A return
to the cold state after four runs on average might interrupt
longer repetitions. Alternatively the model may enter the hot
state too often after unrelated suffix collisions.

Test four times the mean hot duration, one quarter the cold
entry rate and both together. Keep the RFC 0354 initial mass,
observations, emissions and coder fixed. For prior hot mass h
compute entry + floor((survival-entry) h / 65536). Use survival
49152 or 61440 and entry 16 or 4. Compare the joint arm to a
gradient using the identical transition. The fixed reset control
from RFC 0354 is unchanged. No extra state or higher rank.

Use RFC 0352 gates. Require improvement over RFC 0354 coupled.
Credit the joint transition only for a win over both single
changes and its gradient. No new public identifier.

## Matched follow-up

Persistence alone won the development comparison. Freeze this
choice before transfer. Repeat the classical gradient of RFC 0354
at survival 61440 and entry 16 to match that choice exactly.
This follow-up cannot change the selected arm. Require it to
lose on the same panels before crediting the posterior there.

## Decision

Advance persist to full validation. It saved 985 development
bytes, 38 across the endpoints and 52 on Calgary. It beat the
gradient with identical transition probabilities on all three
panels. Joint did not beat persist.
See the [report](../../research/experiments/2026-12-29-support.md).
