# RFC 0241. Retain less stale evidence after a surprise

An opposite count of 255 falls to 130 after an error. This can
leave a frequent context confident long after a section changes.
Test stronger forgetting in the same 12-bit tree representation.
When the opposite count exceeds five replace it with 5 plus
floor((count - 5)/4), then /8 in a separate arm. Also test
a threshold of three and divisor two. Hold the original mixer
fixed. Reject any closure larger than 4096 states. Compare to
the RFC 0239 screen and gates. Combine a winning count rule with
the best fixed rate only if both improve independently. All
temporary methods use isolated builds and private files.

## Decision

Dividing excess evidence by eight won the screen. Alone it saved 511
bytes across Calgary. Combined with divisor 8192 it saved 676.
Neither passed. Keep the fading rule as an ablation for the next
experiment.
[Results and limitations](../../research/experiments/2026-12-17-lags.md).
