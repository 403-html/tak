# RFC 0243. Interleaved byte histories

Records may contain a changing value between repeated fields. A
contiguous suffix forgets the earlier field. AUTO10 skips a byte
or two but lacks longer interleaved pairs. Compare four extra
keys for exact stride pairs at distances 2, 4, 8 and 16 with a
control that combines the previous byte with bytes 5, 6, 9 and
17 back. Also compare the previous pair with the two bytes
before gaps of 1, 2, 4 and 8. Count previous bytes starting at 1.
Keep all existing features, shifts and calibrator settings.
Use the RFC 0239 split and gates. Test combining the strongest
passing group with RFC 0241 only if the independent result beats
AUTO10. All matching decisions are causal and filename-free.

## Decision

Stride pairs won the screen. They saved 1,541 bytes on Calgary,
below the standalone threshold. Test with the independent fading
rule.
[Results and limitations](../../research/experiments/2026-12-17-lags.md).
