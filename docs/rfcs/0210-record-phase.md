# RFC 0210. Distinguish record fields by position

Differencing in 0209 made changing data harder to predict. Keep
original bytes for prediction. Test two ways to share information
when a stride repeats many times. Require at least 64 repetitions
in the preceding 3584 bytes. Use the exhaustive 0209 detector.
First transpose bytes by column in the next 4096-byte chunk,
including a partial row. Invert with the same decoded history.
Second keep order and replace keys 4 through 11 with field phase,
above, a linear extrapolation, their combinations and recent
history. Use the eight-key 0208 model for longer strides in this
second arm. Evaluate kennedy.xls and ptt5 first. Require a strict
win against method 5 on the spreadsheet and no more than 1.25
times the FAST12 image size before broader tests.

## Decision

Reject both as candidates. Phase improved the spreadsheet over 0208 but
missed method 5. Retain phase as a control.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
