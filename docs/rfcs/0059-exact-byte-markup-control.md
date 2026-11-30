# RFC 0059: Check delayed markup with exact byte contexts

- Status: Rejected at the held-out transfer gate
- Date: 2026-11-30
- Scope: Classical predictive diagnostic
- Format change: None

RFC 0058 found a delayed angle-bracket dependency in coarse class
contexts. Test whether it reduces exact byte prediction loss after
conditioning on the exact previous byte. Use the same delayed state
and frozen training and evaluation windows as RFC 0058.

Compare a KT-smoothed exact bigram with a delayed-state bigram whose
rows back off to that same bigram with 16 pseudo-observations.
Also compare a stronger control conditioned on the class of the
second previous byte and the exact previous byte. Smooth it with
16 pseudo-observations from the bigram. Test delayed state on top
of that control, with the same smoothing strength. Every model
predicts the exact target byte. Use frozen training counts.

Advance only if delayed state improves on both matched controls by
at least 0.005 ideal bits per input byte in pooled enwik9 and on
Silesia xml. Give every model its fitted parameters for free.
The diagnostic does not use TK32's parsed literal events and
does not measure compressed size.

## Result

The delayed state saves 0.092972 bits per input byte over the
bigram and 0.010598 over the stronger recent control on pooled
enwik9. It adds 1.742266 and 1.415496 bits per input byte on
held-out Silesia xml. Reject transfer and stop before codec work.

[Experiment report](../../research/experiments/2026-11-30-exact-byte-markup-control.md)
