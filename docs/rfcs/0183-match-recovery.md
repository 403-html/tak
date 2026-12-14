# RFC 0183. Recover longer matches after a mismatch

## 1. Hypothesis

A common four-byte suffix can hide an older and longer match.
Retain one last position per hash for suffixes of length 4, 6, 9 and
16. Try all four when the current match ends. Keep the longest verified
suffix up to 64 bytes. Break ties in favor of shorter keys. The copy
predictor still emits evidence and never copies bytes without coding.
Use one table of 2^19 positions per key length. Compare against a
four-byte-only table of 2^21 positions and the RFC 0182 control.
Use unchanged features, adaptive maps and count updates.

## 2. Test

Apply the RFC 0182 screen. Require a smaller aggregate than both
controls before advancing the four-key arm. Reject on any mismatch.
Only prior positions can provide evidence. The extra three tables
require six MiB. No new public format or decoder.

## 3. Decision

Reject. Multi beat g by 261 payload bytes and single by 268 on
the short panel. On the 16 MB pilot it cost 2,764 bytes against g.
Use H(h), H(e(6)), H(e(9)) and H(e(16)) from RFC 0163 in that
order. Always update all four positions. Skip position zero.
[Results](../../research/experiments/2026-12-14-fields.md)
