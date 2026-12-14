# RFC 0179. Defer the exact separator and letter case

RFC 0168 inserts a marker before each uppercase byte. RFC 0177 adds
folded byte histories but the match predictor still sees the original
bytes. Test a primary stream in which line feeds become spaces, ASCII
uppercase becomes lowercase, or both. Follow it with exact binary
choices in the same arithmetic stream. This lets the flag model use
the whole folded word, which a causal case marker cannot see.
Charge both sets of decisions. Use RFC 0175 and 0177 panels. Compare
against direct prediction with the same block size. Stop before format
work if it fails to save bytes on book1 or the middle enwik9 window.

## Decision

Reject unconditional folding. e-1 (LF) used 125,905 bytes on raw5,
e-2 (case) used 127,185 and e-3 (both) used 128,811. The unchanged
direct payload was 124,487. The prototype used a shared and a local
logistic row over 15 histograms with letter-only lookahead up to 16
bytes. On book1, e-1 saved 5,380 bytes. Test the narrower hypothesis
in [RFC 0180](0180-wrap-prediction.md).
[Measurements](../../research/experiments/2026-12-14-wrap.md)
