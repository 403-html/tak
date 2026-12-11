# RFC 0143. Code the short-window diversity discount

ATD1 uses the RFC 0139 ATS1 decoder with this change. At the start of an active rank, let n and d be the occurrence count and distinct symbol count over the last 16 runs excluding the front. Let a0,b be the original short and long masses. Set a=floor(a0*n/(n+d)). An active short window contains at least two distinct symbols, so n+d is positive. Save the original base B=Q−a0−b and the enlarged base D=Q−a−b. Use a and b in the existing rank bit probabilities. After coding the rank let c be its final base mass. Set c0=floor(c*B/D). In the long posterior use final_long+floor(c0*w/Q). In the hot posterior use Q−c0+floor(c0*floor(Q*h/(4Q−3h))/Q). These formulas assign the discounted short probability to the short, hot state when the base supplies its emission. Apply the ATS1 transitions and smoothing.

Freeze the complete-stream gate against ATS1 on Calgary, the enwik9 windows, both RFC 0140 transfer panels and the third transfer panel reserved in RFC 0141. Run full enwik9 if the new profile wins every pooled panel. Require exact restoration below the existing process limit. Log failures without tuning the formula. This research stream uses the same framing and decoder block size.

The RFC 0135 independent trace yields hexadecimal 3e4262acb5b7b702 for ATD1.

## Decision

ATD1 passed all six panel comparisons and produced 182,570,705 bytes on full enwik9. [Complete artifact comparisons](../../research/experiments/2026-12-11-alphabet-trust.md)
