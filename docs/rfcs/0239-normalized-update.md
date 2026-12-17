# RFC 0239. Normalize the field mixer update

The fixed learning rate gives larger changes to the next logit when
long histories all fire. Late bits with redundant confident predictors
may benefit from a smaller step. Compare the AUTO10 mixer to a
regularized normalized update. Let E be the sum of squares of all
59 features, including bias and match. Replace the denominator 16384
by 4096 plus floor(E/512). Compare a weaker normalization using
1024 instead of 512 and fixed 8192 and 32768 controls. Round each
signed feature update toward zero. No new information enters the
predictor. Use the same coder, calibration and complete framing.

Screen bib, geo, news, obj2 and paper5. Require lower summed bytes
than AUTO10 and a lossless round trip under 1 GB. Advance the best
arm to all Calgary members. Require at least 0.5% fewer bytes than
AUTO10, with each at most 1.25 times baseline, before promotion.
Require a net saving on standard Canterbury and two 1 MiB enwik9
windows as separate transfer panels. Retain the large-file method.
Use one warm-up and five timed rounds for accepted Calgary results.

## Decision

Both normalized updates grew. The faster fixed update saved 462
bytes on the five files but grew 51 bytes on Calgary. Reject all
four as standalone changes.
[Results and limitations](../../research/experiments/2026-12-17-lags.md).
