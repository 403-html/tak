# RFC 0309. Exact quotients for live rank intervals

The count table in RFC 0305 removed 18 divisions. Rank decisions
still divide once for each of 20 interval masses. Let d be remaining
mass plus one, and n be 4096 times left mass plus 2048. Require the
exact integer quotient floor(n/d). The maximum piece length bounds
d by 125,000,001. Standalone runs allow 200,000,001. Left mass is strictly below d.

Test a 4096-entry integer reciprocal table for d below 4096 and
ordinary division otherwise. Store ceil(2^40 / d). Then n d < 2^36
and the excess before truncation is less than 1/d. The unsigned
product is below 2^53.

Compare a binary64 quotient using exact integer operands. In Rust
the division rounds to nearest with ties to even. Both operands are
below 2^40. A noninteger result below 4096 is at least 1/d away
from either adjacent integer, above 2^-28. Rounding error is below
2^-40. Integer quotients are exactly representable. Truncation thus
recovers the specified integer result. No reciprocal approximation
or fast-math flags. Keep the integer rule normative.

Use RFC 0305 payloads, complete panels, warm-up, repetitions and gates.
Recheck complete hashes and restored bytes. Stop on any discrepancy
or memory violation. No stream change.

## Decision

Reject both. Binary64 lowered median decode time by only 1.20%.
The integer table raised it by 3.65%. Keep the original division.
See the [report](../../research/experiments/2026-12-28-density.md).
