# RFC 0215. Ablate the text calibration on repeated columns

The 0214 joint model misses method 5 by 985 bytes. FAST12
interpolates on preceding bytes even when another axis predicts
the next byte. Compare no calibration in short rows with substituting
the above and two-rows-above bytes for the preceding byte pair
in the calibration stage only. The mixer keeps its old inputs.
Keep all other state, gates and inputs fixed. For the no-calibration
arm skip both prediction and update on those bytes.

## Decision

Reject for selection. Vertical improved on joint. Omitting calibration
lost. Retain vertical as the next control.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
