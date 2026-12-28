# RFC 0320. Exact multiplication for neighborhood rates

The four-source RFC 0319 feature performs up to 32 extra integer
divisions per rank decision. The exposures do not change between
bits. Replace each division floor(65536 c / d) by the high part
of c times ceil(2^48 / d), shifted right by 32. Look up the
multiplier once per source, horizon and direction after each run.

For 0 <= c < d <= 32769 the error before flooring is less than
c / 2^32 for positive c. This is less than 1 / d since c d < 2^31.
Zero stays zero. The product is below 2^48 + 32768. Use u64.
The table needs 32769 entries. Also accumulate four edges together
per source to avoid computing the same addresses twice.

Keep the private identifiers. Require identical artifact digests
and restored bytes for the 23 inputs. Run a second pass in reverse
method order on development. Compare summed decode times for the
two orders against contemporaneous four-source and base controls.
Require at least 5% less decode time than four, no encode regression
and pooled decode at most 1.25 times base. Use the same time limit
relative to base on the transfer panels. No model selection or
stream changes.

## Decision

Reject. The paired decode saving of 3.1% missed the 5% gate.
See the [report](../../research/experiments/2026-12-28-priors.md).
