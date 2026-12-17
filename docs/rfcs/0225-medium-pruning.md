# RFC 0225. Reduce medium text prediction cost

MC12 won the three Large Corpus sizes but spent more time and memory
than ZPAQ method 5 on both text files. Test whether pruning redundant
keys can reverse all three costs while retaining the size wins.
Keep the four-symbol route fixed. First reduce MF12 from 2^23 to
2^21 trees. Compare the same capacity with a compact field model.
Use FC12 text orders zero through six, four word keys, a class key
and four structural keys. Keep full calibration. Screen both texts.
Reject any file at least as large as method 5. Prefer the smaller
model if it passes. If needed, address the largest time cost next.

The milestone requires smaller complete files, lower median encode
and decode wall times and lower peak RSS for both operations than
method 5 on each of the three files separately. One worker, decimal
GB per process, one warm-up and five measured runs. No trial encodes.
Freeze before testing two unrelated text files, a log and a document.
Limit transfer size to 1.25 times MC12. Require exact cmp. Check
Calgary, standard Canterbury and the previous two XML windows.

## Decision

Both arms passed the initial size test. The 28-key arm still spent
17.991 seconds decoding bible.txt. The 16-key arm spent 9.870.
Advance the latter to [0226](0226-compact-interactions.md).
[Full costs](../../research/experiments/2026-12-17-field-budget.md).
