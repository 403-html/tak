# RFC 0266. Specialize the rank mixer by front symbol

The geometry switch pools distinct front symbols. In a sorted
column, recent length and rank evidence may have different
reliability after whitespace and punctuation or a letter.
Train a second fixed-point row per group and front byte. Add
its weights to a shared row before estimating the frequency.
Compare with the existing geometry model. Retain the posterior
switch. Use the same screens and stop rules as RFC 0265.

## Decision

Reject. The extra row added 332 pooled bytes. Do not spend
a full stream run on this specialization. No format change.
See the [measurements and configurations](../../research/experiments/2026-12-20-tiny.md).
