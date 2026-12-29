# RFC 0354. Carry evidence from rank to singleton prediction

When a five-symbol suffix recurs and its previous successor is
unexpected under plain, the previous run length class may be
unusually reliable too. A bigram has neither the previous suffix
nor evidence from intervening rank decisions. RFC 0127 only
scored whole symbols. Test the dependency within the actual coder.

Use the newest exact five-symbol successor and its singleton flag.
When its rank remains live, hot emits frequency 4080 for the
predicted bit and 16 for the opposite. Cold emits the existing
RFC 0343 plain mixture. If the decoded symbol agrees, also predict
the first length bit. Otherwise or at any other site use cold
alone. Train plain on its own predictions throughout.

Start each piece at hot mass 64 of 65536. Mix with RFC 0174
rounding. After each covered bit multiply by the diagonal observed
likelihoods. For products L and R of hot and cold prior masses and
observed frequencies, set hot mass to floor(65536 L / (L+R)).
After the whole run apply a two-state transition with hot survival
3/4 and cold entry 1/4096. Use floor(16 + 49136 h / 65536) for
hot mass h. Products fit u64. No transmitted model or lookahead.

Compare against the RFC 0332 classical gradient with identical
inputs and transition, a posterior reset to 64 between runs,
and the posterior with rank alone. Require wins over all three
and plain to credit the coupled chain. Apply the RFC 0352 gates.

## Decision

The coupled posterior beat all three controls. It saved 918 of
the 948 required bytes. Keep it as a research control without
claiming a transfer win.
See the [report](../../research/experiments/2026-12-29-support.md).
