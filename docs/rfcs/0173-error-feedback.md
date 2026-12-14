# RFC 0173. Short memory of mixing errors

The same log-odds correction can overshoot when recent gradients
point in different directions. Test a moving average of the learned
weights in RMA0. Predict with the average but train the ordinary
weights on their own estimate. As a second trial track the signed
error locally by second-stage calibration. Use only decoded events
and deterministic integer operations.

Use the three RFC 0171 slices. Require at least 0.1% pooled savings
against RMA0 with no change in metadata, exact restoration, bounded
memory and at most 1.25 times control size on any reserved transfer
file. Reserve /usr/bin/objdump and /usr/share/zoneinfo/tzdata.zi.
Require a strict complete enwik9 win to keep a change.

Use the normal weights and their own training error for both trials.
For avg start a second row equal to the initial weights. Use this row
to code and move each coefficient toward the trained value by 1/32
of the signed difference, truncating toward zero.

For sse, index by group, score bin and each of eight contexts.
Clamp the score to ±3072, add 3072 and divide by 256 to get the bin.
Use zero, g, 16 age(a)+age(b), f, the last 12 history bits,
256a+b, floor(p/256) and floor((1536+x22)/128). Use RFC 0171 ages
for most recent runs and zero-based inputs. Hash as in RFC 0157
with (8 group + context index) × 25 + bin as the first factor.
Start all 2^20 offsets at zero. Add the floor of their sum divided by
4096 to the clamped score, then clamp again. Train each offset with
four times the corrected frequency error and limit it to ±2^20.

Also test two normalized update rules. Large feature vectors can
move the next similar prediction by too much. Divide the gradient
by 8192 plus the floor of the squared input norm divided by 2048
or 4096 instead of a fixed 16384. Use 64-bit arithmetic for the norm.

## Decision

Reject. All four increased pooled size over RMA0. Preserve RMA0
unchanged. [Results](../../research/experiments/2026-12-13-rank-mass.md)
