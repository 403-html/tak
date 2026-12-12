# RFC 0157. Conditional log odds for sorted runs

A repeated symbol can return to the same move-to-front rank after very different gaps in bytes. Its last run length and the intervening rank sequence may distinguish continuing local repetition from a change of alphabet. Test a bounded classical logistic mixture over XGC1 and empirical count predictors. Compare against XGC1 and a matched version that projects the joint posterior onto its marginals after each rank. Keep the 4096-transition window, rank and length paths, transform and framing fixed.

Use Calgary as development data. Screen the complete artifacts on the three RFC 0156 windows and transfer panels. Reserve /usr/bin/g++ and /usr/share/gdal/nitf_spec.xml for a binary and XML check (the XML is reused). Require improvement over XGC1 on Calgary, pooled windows and pooled transfer before full enwik9. Reject any byte mismatch or process above 1 GiB. Measure startup and model cost. Test a smaller context set if startup or sparse counts erase the gain. No stable identifier.

## Decoder

LMJ1 follows XGC1. LMP1 adds the RFC 0147 projection after the joint update. Both correct only the probability sent to the range coder. Update the original models with the same decoded bit and uncorrected estimates. All state starts fresh per block.

Use the RFC 0156 decision tag (rank level, 256 plus low eight prefix bits, 512 plus length level, or 768 plus low eight length prefix bits). Let f and o be the two front symbols after moving the ranked symbol for length decisions, before moving it for rank decisions. Use g = 4 min(3,rank level) + min(3,previous length level), with the previous rank level during rank prediction. Levels are integer base-two logs. For each completed run append six bits to h, three for the capped level of rank+1 and three for the capped length level, each capped at seven. Keep the low 18 bits. Let gap and old be levels of one plus bytes since the last completed f and o respectively. Let l be the level of one plus the last completed length of f. Initialize positions, lengths and h to zero.

Use ten keys in order, 0, f, 256f+o, o, g, h mod 4096, h, 16f+g, 32gap+l and 16old+g. For key i starting at zero multiply (16 tag+i) by hexadecimal 9e3779b9, XOR the key and multiply by hexadecimal 85ebca6b. Use the high 20 bits after unsigned 32-bit wrapping. Each index holds zero and one counts a,b initially zero. Read all before updates. In key order, if the observed count is 255 halve both rounding up. Increment the observed count. Replace the opposite count c above five with 3+floor(c/2).

Compute L(n) by normalizing n to [2^30,2^31) by left shift and starting with its original level. Append eight bits by squaring the normalized value, shifting right 30 and appending whether the result reaches 2^31. If so shift it right one before the next step. Define S(p)=L(max(p,1))−L(4096−p). Inputs x are S(original zero frequency), 256 and S(floor((4096a+1024)/(a+b+1))) for each key. Select weight row 8 floor(tag/256)+min(7,tag mod 256). Initialize each row to (65536,0,…,0). Floor the signed 64-bit dot product divided by 65536. Clamp to ±3072. Use the smallest q from 1 through 4095 minimizing the absolute distance of S(q) from that score. After decoding add trunc((4096[bit=0]−q)x/16384) to each corresponding weight and clamp to ±262144. The products for L stay below 2^62. The dot product magnitude stays below 12 × 262144 × 3072.

## Conformance

Use tag 513 for 4096 successive bits numbered i from zero. Cycle original frequencies 1, 2048, 769, 4095, 3821, 2043, 1917, 375. Use key j = floor(i/(j+1)) mod 5 and observed bit one if (13i+floor(i/27)) mod 17 is below 6. Apply RFC 0119's numerical frequency digest to q. Independent integer evaluation gives hexadecimal c253bbe9adca5283.

## Decision

The pooled correction advanced on all three required screens. Retain for research. [Measurements and limitations](../../research/experiments/2026-12-12-run-mixture.md)
