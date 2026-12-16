# RFC 0209. Separate fixed records from raster correlation

## Hypothesis

Canterbury kennedy.xls has many fixed records. A counter advances
between rows, so equal bytes and constant increments should both
be predictable. FAST12 instead chooses a raster method. The
automatic profile loses Canterbury independent totals to method 5
by 15,915 bytes. Test first and second modular differences on
highly repetitive rows. Neither row width nor file type is given.

## Procedure

At each 4096-byte boundary infer the stride from the original
decoded prefix. Compare all 3584 consecutive bytes to avoid
aliasing a regular sampling interval. Apply the RFC 0208 bit
threshold with 3584 samples. For each detected stride L, try
subtracting the byte L back, or twice that byte minus the byte 2L
back, modulo 256. Invert by addition on the restored prefix.
Apply to a complete 4096-byte chunk or the remaining tail.
No transform when no stride qualifies. Test direct prediction on
residuals. Require smaller totals on both mixed streams than 0207,
and lower size than method 5 on kennedy.xls before proceeding.
Also measure the shared image. Preserve the RFC 0207 gates and
test the sequences with pic and ptt5 excluded.

## Decision

Reject both transforms. Both increased sequence sizes over continuous
prediction and missed the spreadsheet gate. Change contexts instead.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
