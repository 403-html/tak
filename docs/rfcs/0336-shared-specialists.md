# RFC 0336. Share training between sparse geometry specialists

Dg58 starts every specialist from one input. A rare combination of
rank and length may see too little data to learn all coefficients.
RFC 0277 limits selection with frozen estimates. Change the
specialist estimate itself.

Compare three initializations against Dg58. On the first visit to
each group and geometry copy the current general weights once.
Alternatively make the specialist a residual over the current
general row throughout. Start the residual at zero. Add it to the
general row with the usual weight clamp for prediction. Train
only the residual from the specialist error. Keep ordinary general
training independent. Test both the normal and half residual step
to control for doubling updates. All scores precede the current
outcome. Keep the two existing mixture memories.

Use RFC 0335 gates and limits. Copy needs 16 seen flags per group.
Residual replaces the existing specialist row. Weight sums fit i32.
Keep all normalization and training integer. No side information.

## Decision

Retain the original initialization. Copying saved six bytes and
both residuals grew.
See the [measurements](../../research/experiments/2026-12-29-memory.md).
