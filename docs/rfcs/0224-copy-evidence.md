# RFC 0224. Correct for the predicted symbol's base frequency

The 0222 copy estimate assumes chance agreement is 1/4. The pic
projection failed the 1.25 limit. A frequent symbol can agree
without providing evidence for copying. Estimate expected hits
by accumulating the base probability of the actual guess by
length. Solve observed = w * 63/64 + (1-w) * expected. Clamp
w to [0,1] and set it to zero for a nonpositive denominator.
Compare correction alone and correction plus a conservative gate.
Restrict the latter to four distinct symbols each between 1/8
and 3/8 of the first 65536 bytes. Check the entire alphabet before
encoding. Delegate all other small alphabets to EX12. This gate
tests the regime where the copy emission can be sharply separated
from chance. Keep 0222 and 0223 rejected on their original gates.

Require a win over method 5 on the four-symbol development file
and the 1.25 cap on both previously failed projections. Freeze
before projecting Calgary news and obj2 by retaining their two
low bits. Require both within the same cap. Add a balanced
deterministic control from the low two bits of each byte in
SHA-256 digests of successive little-endian u32 values starting
at zero, 32768 digests. Require selection and the same cap.
If neither passes, keep the 0221 text result alone. Where both
pass prefer the ungated arm. Preserve short-file routes through
1 MiB in the combined selector. Evaluate the four-symbol gate
on projections irrespective of size to avoid trivial passes.

## MC12 selection

MC12 is a research encoder option. Delegate sizes outside (1 MiB,
8 MiB] to EX12. Otherwise read 65536 bytes. Give the CT12 header
test from RFC 0219 priority. Choose QD12 only if the prefix contains
exactly four symbols with 8192 through 24576 occurrences each and
no other byte occurs in the rest of the input. Stop the check on
the first disqualifying chunk. Next choose MF12 for sizes through
4 MiB if more than four distinct bytes occur in the prefix and at
least 95% of prefix bytes are 9, 10, 13 or 32 through
126. Use MIX12 otherwise. No trial encode. The stream records only
the selected method. Existing identifiers and TAK-C are unchanged.

## QD12 private decoder

Inherit the [MS12 framing and rejection rules](0217-record-identifiers.md)
with ASCII QD12, 8 MiB maximum blocks and the following payload.
Start each block with four strictly increasing unsigned bytes. Reject
short or unordered alphabets. The remaining bytes use the existing
binary arithmetic coder and padding rule. Output n symbols and check
the CRC over their original byte values. No external dictionary.
Map sorted bytes to indices 0 through 3. Use Q = 196608. All divisions
round down. Start each block with empty history and no copy.

1. For the preceding four indices take counts A, initialized to
   one per symbol. For the preceding seven take counts B, initialized
   to zero. Left pad missing indices with zero. Use separate tables.
   Let S and T be the respective row sums. For each symbol i compute
   P[i] = max(1, Q*(B[i]*S + 128*A[i]) / (S*(T+128))).
2. Once eleven symbols exist, look up the most recent earlier position
   with the same preceding eleven indices. If no copy is active and
   this position exists, start a copy there with length 11. Record
   the current position even during a copy. The guess g is the symbol
   at the copy position. Overlap is permitted.
3. For each length capped at 32 keep hits H, trials N and accumulated
   chance mass E, initially 1, 4 and Q. Set D = N*(63*Q/64) − E.
   Use w = 0 without a copy or for D ≤ 0. Otherwise use
   w = min(Q, max(0, H*Q − E)*Q / D). Use saturating subtraction.
4. Mass M[i] = (Q−w)*P[i] + w*C[i], where C[g] = 63*Q/64 and
   other entries are Q/192. Without a copy the second term is zero.
   Bisect indices in sorted order twice, taking the low half for bit
   zero. For lower mass L and total mass U of the current interval
   use zero frequency clamp((4096*L + U/2)/U, 1, 4095). Use the
   selected half for the next bit. Output its final symbol.
5. For an active copy increment N and add P[g] to E. On a hit,
   increment H, copy position and length. On a miss cancel the copy.
   Increment the observed entries of A and B. Append the new index
   and retain the latest eleven. Repeat from step 1.

Use u32 counts and positions and u64 mass arithmetic. With n ≤ 2^23,
Q*(n+4)*(n+128) < 2^64. Q²*(n+4) also fits. Bit sums need at
most 4*Q². The direct table has 2^22 four-byte positions. No
input-supplied count controls allocation. The fixed vector for
`abcdabcdabcdabcdabcdabcdabcdaabbccdd` has payload
`61 62 63 64 22 b5 7b 67 b6 d5 c0`.

## Decision

Retain MC12 as an opt-in research profile. Reject unconditional
correction. The projected image exceeded the cap. The gate passed
both old projections, both new projections and the uniform control.
The forced and guarded method agreed on the eligible development
file. The combined profile beat both external profiles on every
Large Corpus member. Keep EX12 as a lower-memory option for text.
[Measurements](../../research/experiments/2026-12-17-large.md).
