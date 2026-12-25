# RFC 0290. Score token boundaries before substitution

The gross byte gain treats a word surrounded by fixed markup like
one with many different neighbors. Fixed boundaries could already
be cheap to encode. Alternatively, varied neighbors could make the
substitution less predictable. Test both directions before changing
the dictionary policy.

Use the RFC 0289 build as control. On the same sample and eligible
words, count left and right bytes separately. Use symbol 256 for
a missing neighbor. For each side let C be the sum of squared counts.
For a word with n uses define Q = floor(1024 (Cleft + Cright) / n²).
Q is twice the mean collision probability in units of 1/1024.
Multiply the RFC 0288 gain by 2048 + Q (fixed) or 4096 − Q (varied).
Break ties by word. After selection assign codes in ordinary gain
order so an unchanged subset has identical bytes. No extra metadata.

Compare complete DH01 streams over the three 2 MB development windows.
Require exact restoration, at least 0.1% pooled savings over DH01
and a win on two windows. Only advance the smallest passing policy.
Require both endpoint wins and a Calgary total win before full scale.
Stop on any file above 1.25 times control or any decimal GB violation.
Do not select between candidates at runtime.

## Decision

Reject both. Fixed grew by 86 bytes and varied grew by 108.
Each won only one window. Stop before transfer. Keep the gain
rule and unchanged DH01 format. See the [report](../../research/experiments/2026-12-25-token-speed.md).
