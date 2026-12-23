# RFC 0283. Change suffix collation without changing spelling

A case marker can split one suffix neighborhood into two.
Interleave upper and lower case in the sort alphabet instead.
Compare static case adjacency, descending byte frequency
and an order learned from predecessor distributions. Charge
a full 256-byte inverse permutation for learned orders. Also
reverse individual ASCII words as a separate involution.
Keep the RFC 0280 control, data, framing and gates. One sort
per arm. No file-specific decisions or side dictionaries.

## Decision

Reject all four. The nearest-predecessor order was smallest but
cost 6,325 extra bytes.
See the [report](../../research/experiments/2026-12-21-collation.md).
