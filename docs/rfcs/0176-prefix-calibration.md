# RFC 0176. Prefix calibration after mixing

The four PFX1 rows share one update error. Their sum may overstate
evidence when several near-identical suffixes vote together. Measure
frequency correction after mixing, conditioned on the current byte
prefix, previous bytes and context support. Use PFX1 counts and a fixed
table limit. Compare learning rates with calibration disabled. Use
RFC 0175 gates and transfer split. Stop if no improvement on both
book1 and the enwik9 development window. This classical test adds no
side information.

## Development procedure

For b-D-R-W keep PFX1 and update the mixer with its own error and
divisor 2^D. Let d be depth, s bit shift, a active match, f last byte,
P prefix, c class history and r the low five bits of recent prediction
errors, initially zero. Append one for a wrong prediction using the
uncorrected frequency q. Predict one iff q < 2048. Before each bit
read seven rows at the following indices.

    P
    256+16d+s+8a
    512+f
    768+(c mod 256)
    1024+((241P+f) mod 16384)
    17408+((241 pair+P) mod 32768)
    50176+256r+P

Initialize each row's 32 entries j to 4096 times the RFC 0157 inverse
at 256(j−16) clamped to the inverse range. Split S(q)+4096 into index
i and remainder v by division by 256. For each row interpolate its
entries i and i+1. Shift each right six before multiplying by 256−v
and v respectively, sum and shift right 14. Let U sum these seven
results. Code using ((16−W)q+floor(WU/7)+8) shifted right four,
clamped to 1 through 4095. For each of the 14 entries x add
floor((target−x)/2^R), target 2^24+2^R for zero and zero for one.

Advance b-14-6-12 to the extent screen. It improved both book1 and
obj2 and all three windows. It did not beat max6 on book1.
[Measurements](../../research/experiments/2026-12-14-wrap.md)
