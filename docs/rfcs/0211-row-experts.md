# RFC 0211. Predict counters across rows

The phase model stores a predicted byte as a context key. It
must relearn the mapping from that key to the byte. Reuse the
two match features for an explicit prediction instead. In short
rows only, predict the byte above when the last difference is zero.
Otherwise extrapolate the difference modulo 256. Set match length
to four for a live prediction. Stop using it at the first incorrect
bit. Compare unconditional prediction with requiring that both
preceding differences agree. Keep the original match finder and
advance it independently. Use the same spreadsheet and image
gates as RFC 0210. Do not select by input name.

## Decision

Reject both. Even the consistency check lost to phase. Test separate state
without replacing match evidence.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
