# RFC 0337. Remember the sign of errors across geometry returns

RFC 0278 varied confidence across a whole group. Here the same
geometry can repeatedly underpredict zero even when the most
likely bit changes. A bigram misses intervening prediction errors
and the return to a particular rank and length geometry.

Keep Dg58's predictions and updates. For each decision group and
geometry carry a two-entry state over successive visits. Compare
against sharing one state across geometries per group. Given zero
frequency p, let d be floor(p (4096-p) / 16384). Use emissions
a=p+d and b=p-d. Both stay in 1..4095. Mix them with the current
state using RFC 0174 rounding. Only this mixture reaches the coder.

For the rank-two arm multiply the state by the diagonal matrix
of observed masses and the RFC 0174 symmetric transition. Use its
integer posterior H. For the matched classical control update
the same initial weight 32768 by adding (y-mix)(a-b)/256 with
signed truncation and clamp to 16..65520 as in RFC 0332. Here
y is 4096 for zero and zero otherwise. Use the same emissions and
visit sequences for each pair. The state table uses 4096 bytes.

Apply RFC 0335 gates. Require a strict win over both the matched
classical model and pooled posterior before crediting the tensor
return model. No higher rank or extra transmitted data.

## Decision

Reject the signed bias state. It lost to both the matched
gradient and Dg58.
See the [measurements](../../research/experiments/2026-12-29-memory.md).
