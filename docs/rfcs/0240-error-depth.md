# RFC 0240. Condition suffix trust on recent prediction errors

Two occurrences of the same byte pair can follow a predictable
quotation and an abrupt change of field. The next bit can depend
on the support depth of the longest suffix, the current bit prefix
and the last four pre-calibration mistakes. The rejected byte
bigram cannot distinguish these histories. RFC 0192 used current
word agreement and the last byte. Here test whether recent errors
change the value of long evidence at a particular prefix.

Use the RFC 0239 split and gates. Start with the unmodified AUTO10
update. Add a mixer correction with g = 16 times the active match
flag plus the last four errors, newest low, and h = 256 times
contiguous depth plus bit prefix. Errors compare the uncalibrated
zero frequency against 2048 as in RFC 0176. Reset at block start.
Compare a full table W[g,h,k], additive W[g,k]+V[h,k] and the
rank-two tensor train U[g,r] V[r,h,k] summed over r. Keep the
same inputs for all three. Test each additive component alone.
No side information. Require the tensor to beat both joint controls
on the complete screen before advancing it. Do not raise rank.

Use RFC 0192 integer operations with h replacing f. Set U[g,0]=128
and U[g,1] to 128 if the previous prediction was correct and
-128 otherwise. Dense and single components use 256. For the
additive control use 128 per component. Use the same error to
train all active weights. No new public format.

## Decision

Reject the tensor. Its 214,223 bytes exceeded dense by 229 and
additive by 67. The error-only row won the screen but saved just 644
bytes across Calgary. No higher rank.
[Results and limitations](../../research/experiments/2026-12-17-lags.md).
