# RFC 0198. Can a smaller direct table beat method 5 on all five measures?

## Hypothesis

AUTO9 spends 100 MiB on trees for two long Calgary files. Most
contexts in a short file receive little training. Halve the maximum
tree count. Keep the same direct predictor, wrap rule and raster
precedence. Fewer trees may reduce cache misses enough to offset
replacement cost. Compare against both AUTO9 and ZPAQ 7.15 method 5.
This is a Calgary resource comparison, separate from the M2g size gate.

## Conditions

Use one logical CPU for all three profiles, the same 18 independent
inputs, fresh complete outputs, one warm-up and five measured runs.
Rotate order. Count CLI startup, selection, all artifact bytes and
metadata. Time verification separately for all methods. Require
lower total bytes, lower median sums of encode and decode wall
times, and lower maximum process RSS in both directions than method
5. Require fewer than 1.01 times AUTO9 bytes. Require exact restoration,
a decimal GB per process and at most 1.25 times AUTO9 per transfer file.
Reserve the system assembler and the MIME XML database for transfer.
Keep AUTO10 as the size reference. Do not rank a screen as a
published full result. If the reduced table fails, test a new
hypothesis before changing parameters.

## Decision

Reject. The smaller table reduced memory, but median encoding
was slower than method 5. The prototype ran in isolation.
Do not decode its private payloads as AUTO9. See the
[measurements](../../research/experiments/2026-12-14-lean.md).
