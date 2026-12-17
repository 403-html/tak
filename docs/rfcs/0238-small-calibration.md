# RFC 0238. Spend the remaining encode time on calibration

NCOL clears the xz gate. Can the non-column part also clear the
802,791-byte historical Calgary bzip3 total while keeping median
encode time below xz? Hold the stride and short binary decisions
fixed. Replace remaining TBR1 blocks with the fixed TCF9 model.
Compare its compressed sizes first. If too large, test LMJ2 on
the same subset as a stronger control. Reject any arm above the
size target before adding a native command. Screen complete
files with the existing Python runner. Its startup time cannot
predict native timings. Keep the 1.25 size guard against xz.
No new tensor or capacity increase.

## Decision

Reject both replacements. TCF9 missed size and LMJ2 missed time.
No model change or new command. See the [negative results](../../research/experiments/2026-12-17-columns.md).
