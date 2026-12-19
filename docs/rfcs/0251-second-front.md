# RFC 0251. Predict from the second front symbol

The RFC 0249 pilot narrowly cleared the text-only bzip3 size.
A symbol separated by an intervening run may still predict the
next symbol. Compare an additional successor histogram keyed by
the second MTF entry against one keyed by the first entry and
capped run geometry. Retain the three local windows and first
front histogram. Test their combination if both save bytes.
Keep the RFC 0249 time, restoration and transfer requirements.
Use no tensor or rank increase. Favor a smaller table if the
extra state saves less than 0.1% over the cheaper alternative.

## Decision

Reject. Neither single histogram saved 0.1%. Combining them saved
739 bytes over RFC 0249 and missed the paired xz encode time.
See the [pilot table](../../research/experiments/2026-12-17-mass.md).
