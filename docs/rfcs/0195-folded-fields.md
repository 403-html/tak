# RFC 0195. Does punctuation survive line folding?

In RFC 0180 the first pass does not know which space was a line
feed. RFC 0194 uses line position and resets the bracket stack
on each line. Test RFC 0194 in the folded pass, keeping every
separator decision and the selector unchanged. Compare complete
book1 against PWR1. Require a smaller file and a pooled improvement
on the three independently reflowed RFC texts from RFC 0180.
Reject on any growth above 25%, any byte mismatch or more than
1 GiB per process. Do not select by filename.

## 2. Research format FLW1 and selection

Use RFC 0180 section 2 with ASCII magic FLW1. For the folded block
replace the PFX1 predictor with RFC 0194 FLD1. The folded predictor
observes only the folded bytes. Its LF reset therefore never occurs.
Reject a decoded LF before the separator pass. Keep the arithmetic
state across both passes. Use the unchanged RFC 0180 separator
predictor, end test, maximum lengths, checksum and error rules.

AUTO10 applies AUTO9 selection once. Replace a PFX1 decision with
FLD1 and a PWR1 decision with FLW1. Preserve all other decisions.
There is no candidate search and no AUTO10 decoder identifier.
All previously published methods keep their existing meanings.
See [results](../../research/experiments/2026-12-14-nested.md).

## 3. Decision

Book1 fell from 192,240 to 191,735 bytes. The reflowed panel fell
from 95,225 to 94,262. Advance the combined policy as a size-first
research option. Keep AUTO9 available for its lower resource costs.
