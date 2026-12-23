# RFC 0281. Decode the spelling before its case

The markers in RFC 0280 still split neighborhoods. Lowercase
ASCII before sorting. After inverse sorting, predict each
letter's original case from its full word, surrounding bytes
and preceding case bits. Compare with a causal spelling
control. Charge every correction bit and all framing.
Use the same windows, resources, transfer checks and stopping
rules as RFC 0280. The comparison uses the unmodified RMG1
baseline. Reject any byte mismatch. No trial encoding.

## Decision

Reject. The joint model saved 19,594 bytes over the past control.
Case bits and headers still left it 9,440 bytes above RMG1.
See the [report](../../research/experiments/2026-12-21-collation.md).
