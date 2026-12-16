# RFC 0213. Use local column histories across changing alignment

Absolute phase can drift when a row has a different length.
For short strides replace the absolute phase contexts in RFC
0210 with recent values from the same column. A recurring field
can depend on the previous records even if position modulo the
stride has changed. Use the same decoder state and test the
same spreadsheet and raster gates. Also test a separate mixer
row for the combination of current left and above byte. Use
a smaller shared class row as control. Reject the design if
neither variant beats method 5 on the spreadsheet. Preserve
all RFC 0207 and 0208 checks before retaining any change.

## Decision

Reject for selection. Both improved on phase. The cross variant was
smaller but missed the target. Carry it as the next control.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
