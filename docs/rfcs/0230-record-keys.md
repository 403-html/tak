# RFC 0230. Keep record position without a large table

MF12 can close the three size gaps, but its peak exceeds method 5.
The RFC 0226 lean16 arm lost on the log. It retained punctuation
and line-start keys but dropped column and field number. A timestamp
before a repeated message can vary without changing its layout.
Restore the missing field keys with a 2^21-tree budget and three
calibration rows. Compare lean16, its extension by F4 and F5, and
all eight fields after the same twelve non-field keys. Test a
fourth arm with just orders zero through five and the eight fields.
Keep the original order within each group. Use RFC 0228 notation.

Screen the log first. Require smaller size than method 5 and lower
peak RSS in both directions. If no combination passes, test the
small-table MF12 control. For qualifying compact arms screen the
other two misses. Prefer the lowest combined decode time among
qualifiers. Require all six size and RSS wins on the repeated panel
for the new milestone. Times remain separate measures.

## Decision

Reject the four compact variants. Even the smallest result missed
by 206 bytes on the log. The 28-key control passed all three
screens with the smaller table. Retain it as evidence that the
tree budget alone cannot explain the misses. It also uses four
additional calibration rows. [RFC 0231](0231-long-records.md)
isolates the effect of longer histories with three rows fixed.
See the [results](../../research/experiments/2026-12-17-records.md).
