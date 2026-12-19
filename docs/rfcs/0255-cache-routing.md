# RFC 0255. Preserve short-row coding and extend the word history

The class2 screen missed ZPAQ method 5 on a spreadsheet and a
prose file. Test the RFC 0253 lag model, then add two contexts
for words and sparse byte positions. Route short strides to the
existing MS12 model. Compare all 29 complete files with ZPAQ
method 5. Retain the smallest candidate that wins every size
comparison and at least halves the measured total encode and
decode times of method 5 on both corpora. Report xz separately.
Calgary and Canterbury are development data. Keep the RFC 0252
transfer panels for the frozen selection. No trial encoding.

## Decision

The ten-key pilot still lost on plrabn12.txt. Adding a sixth
byte of history and the RFC 0205 calibration recovered that loss.
Neither final variant met the twofold timing requirement in the
first five-round comparison. Preserve this failure. See the
[measurements](../../research/experiments/2026-12-19-cache.md)
and [arithmetic experiment](0258-cache-updates.md).
