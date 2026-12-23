# RFC 0284. Orient suffix groups without recoding symbols

Consider a lexicographic sort that reverses the order within
a group for selected leading bytes. A repeated symbol can
then bring different tails into contact. The inverse can
reverse the occurrence rank for just those bytes. Unlike
RFC 0283 this preserves all symbol values presented to RMG0.
Compare alternating order, reversal on whitespace and reversal
on odd bytes. No transmitted table. Preserve the 24 bytes of
single-piece RMG1 framing with new private magics. Check the
ordinary order for identical RMG1 output. Keep RFC 0280
windows, exactness checks and gates.

## Decision

Reject. Odd came closest at 61 bytes above RMG1. Ordinary order
reproduced all three payloads after restoring the four original
magic bytes.
See the [report](../../research/experiments/2026-12-21-collation.md).
