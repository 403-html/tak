# RFC 0355. Control adaptation by suffix depth

Adding the last three banks saved 184 development bytes in RFC
0352. Sparse inputs may adapt too slowly. Multiplying a logistic
input by two doubles its signed gradient before rounding. It
also doubles the effect of a given coefficient on the score.

Use the six-bank arm. Compare doubling the three longest inputs,
doubling all six, quadrupling only the three longest and halving
only the three longest. Multiply after the existing signed half
stretch. Each value has magnitude below 2100 even at four times
scale because the maximum smoothed odds are 17 to one. Training
products fit i32. Keep the table, features and resets fixed.
Skip unused candidates in all four arms. The live interval
starts at one, so unused zeros never contributed.

Use the RFC 0352 gates and require a win over extended as well.
Do not advance an arm based on its development size alone.

## Decision

The 1016 and 1069 byte savings both exceeded the size gate.
Neither met the 25% decode allowance. Optimize the lookup before
reconsidering.
See the [report](../../research/experiments/2026-12-29-support.md).
