# RFC 0227. Trade redundant orders for structural observations

The 16-key candidate won on all aggregate metrics but missed three
individual timing comparisons. The 12-key model missed the bible.txt
size cutoff by 2,237 bytes. A long word already identifies much of
the contiguous history. Test removing orders five and six, keeping
orders zero through four and adding the pair of current and older
word and the punctuation age key. Compare with retaining orders
five and six but replacing the line-start key with the age key.
Try the same five orders with just four word keys and age as a
ten-key control. Count contiguous depth only through the last
retained order. Use the same three calibration rows and 2^21
trees as lean12. Screen complete sizes, elapsed times and memory.
Require all 0225 gates. Prefer the lowest combined decode time
among new qualifiers. The prior transfer inputs are regressions
now. Reserve the MIME XML database and package status for transfer.

## Decision

Reject all three. The age substitution missed method 5 by 231 bytes
on bible.txt. The ten-key design missed by 3,789. Test larger
tables in [0228](0228-compact-capacity.md).
[Full costs](../../research/experiments/2026-12-17-field-budget.md).
