# RFC 0145. Code recurring run lengths

ELS1 combines the RFC 0143 rank coder with RFC 0144's smoothed length expert. The rank coder never reads the length expert. Keep ATD1's block boundaries and four-byte profile identifier accounting. For each of 256 run bytes maintain the last 16 completed lengths and a hot probability h initialized to Q/2 with Q=65536. At the start of its next run length, let n and d be the sample size and number of distinct lengths. Initialize cache mass v0=floor(3hn/(4(n+d))) or zero when n=0. Set v=v0. Use the existing length magnitude followed by residual bit path and its existing positive base frequency p.

For each bit, retain samples matching its already decoded prefix. Let t be their count and z the count on the zero branch. If v is zero or t is zero, use p and set v to zero. Otherwise set T=(Q−v)pt+4096vz. Code with clamp(floor((T+Qt/2)/(Qt)),1,4095). On a one bit replace z by t−z and T by 4096Qt−T. Set v=min(Q−1,floor(4096Qvz/T)). Update the original model with the observed bit and continue with samples on that branch. At the end compute u=v+floor((Q−v)*floor(Q(h−v0)/(Q−v0))/Q). Transition u to 128+floor(65280u/Q) and store floor((31h+transitioned+16)/32). Append the actual length. Use 64-bit unsigned intermediate products. No cache entries are transmitted.

Require exact bytes and smaller pooled complete streams than ATD1 on all six RFC 0143 panels before full enwik9. Keep failed cells. The cross-panel check also tests whether the separate length improvement survives integration with discounted ranks.

Independent conformance trace. Start with empty caches and use magnitude cap six. For i=0 through 511 use symbol i modulo 3 and length 1+(((i modulo 13) squared+11 floor(i/31)) modulo 127). For zero-based bit index j within that length, set p=1+((137i+503j) modulo 4095). Enumerating the full length paths of the 16 earlier observations gives 5,375 frequencies. Their RFC 0135 FNV-1a digest is bef7c41de1a34676.

## Decision

Retain ELS1 as an experimental profile. It beat ATD1 on all six pooled screens and saved a further 65,012 bytes on full enwik9. [Complete measurements](../../research/experiments/2026-12-11-alphabet-trust.md)
