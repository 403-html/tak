# RFC 0285. Replace frequent punctuation runs before sorting

Frequent separators may occupy whole runs of the sorted
column. Test a reversible dictionary of complete non-alphanumeric
ASCII runs. Include a second arm for alphanumeric runs and one
for both. Select by gross byte savings. Use only absent symbols.
Transmit the entire dictionary with the stream and compare with
unmodified RMG1. No language-specific patterns. Keep RFC 0280
windows, exact comparisons, resources and transfer thresholds.

## Decision

Reject unfiltered dictionaries. Tokens saved 2,902 bytes on the
three windows and 921 on both endpoints combined. Calgary grew by
7,706 bytes. Neither punctuation nor combining both classes
passed the first gate.
See the [report](../../research/experiments/2026-12-21-collation.md).
