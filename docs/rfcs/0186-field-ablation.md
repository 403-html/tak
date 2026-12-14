# RFC 0186. Do field and phrase histories overlap?

## 1. Hypothesis

The first two slices favored punctuation plus record geometry over
punctuation alone. Longer word history also helped. Conditioning
on line position can identify a type of field while a phrase identifies
its content. Appending both sets may preserve complementary gains.
More keys can also increase eviction and update noise.

## 2. Experiment

Use the mark variant of RFC 0185. Insert the four fieldb keys
immediately after fielda. Compare to fieldab and mark. Keep all other
settings fixed, including the table cap. Use the same three slices.
Advance only if smaller in aggregate than both parents, with exact
restoration and no slice above 1.25 times g. Require the RFC 0181
gate at 16 MB. Check the winning pilot against g on independent
binary and structured text before any longer test. Use the system
linker and shared MIME XML database. Stop on any growth above 25%,
a 1 GiB limit failure or a byte mismatch. No format allocation.

## 3. Decision

Both beat fieldab by 5,995 bytes and mark by 2,217. It lost to
stack by 339. Advance both under the parent comparison rule.
[Results](../../research/experiments/2026-12-14-fields.md)
