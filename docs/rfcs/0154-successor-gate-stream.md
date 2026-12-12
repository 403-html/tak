# RFC 0154. Code the local successor gate inside the pooled joint stream

SGC1 implements RFC 0153's pooled immediate update over PJC1. SGS1 is the matched slow update. Test whole artifacts against both on Calgary, enwik9 windows, the five original transfer files, ar/library/ISO JSON, gprof/GDAL specification, and as/GDAL registry. Require SGC1 to win all six pooled comparisons before full enwik9. Disclose the prior structured database, JSON and graph panel independently.

Keep PJC1 framing, short predictor, four-cell update, the length cache, and its exact length bits. Start with no transitions and a single Q16 gate z=32768. After each observed run except the first, insert (previous symbol,current symbol) into a FIFO of capacity 256 transitions, evicting the oldest if full. On an active rank let b be the initial long mass, n the number of transitions starting at its front, and d the number of distinct resulting successors. Set m=floor(b*z*n/(Q*(n+d))) or zero for an empty row. Allocate m to the conditional successor distribution and b−m to the ordinary long alphabet. Save g=floor((bz−Qm)/(b−m)), or z when b=m. For each rank bit compute the conditional zero frequency from counts in the same eligible rank interval with the same rounding and base fallback as PJC1. Combine base, short, ordinary long and conditional frequencies with their integer masses. Update short, ordinary long and conditional in that order using RFC 0135's floored posterior, reserving one base unit and capping by remaining mass. The joint-table update receives the sum of the two final long masses t.

With final conditional mass v, compute u=v+floor(((t−v)g+(Q−t)z)/Q) and next=128+floor(65280u/Q). SGC1 stores next, SGS1 floor((31z+next+16)/32). Inactive ranks only update history. All state resets per block. Products fit u64. No parameters are transmitted.

Independent enumeration of the RFC 0135 rank paths gives hexadecimal 30381aa360d98046 for SGC1 and 16c0d7b445221bcb for SGS1.

## Decision

SGC1 passed the pooled screens and restored full enwik9 from 181,705,407 bytes. [Measurements and controls](../../research/experiments/2026-12-12-joint-stream.md)
