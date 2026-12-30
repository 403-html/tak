# RFC 0381. Spend histogram space on more forecasts

RFC 0379 combined saved 38 development bytes. Does selective
admission still work with one eighth as many long rows?
Use the exact count encoding of RFC 0380. Keep farbank's
1,536 entries per short bank and reduce the five-symbol
histogram to 1,024 entries. Compare ordinary insertion and
combined admission at both 32,768 and 51,200 copy entries.
The larger configuration spends 309,248 bytes, slightly below
the 310,272-byte farbank. Require the large combined arm to
beat both large ordinary and small combined on development
before crediting the combination.

Also test the slimshort budget. Use 1,024 entries per short
bank, 1,024 long and 18,432 copy entries. Compare ordinary
and combined at this allocation of 132,096 bytes against
slimshort at 133,120. Use the same controls, corpus splits,
private streams, byte checks and 1 GB limit as RFC 0379.

Within each budget advance the smallest complete development
sum that beats the corresponding original on at least two
windows and in total, with at most 10% extra pooled decode
time. Require both transfer sums to shrink and keep the time
limit before crediting a size win. Retain all failed trials.
Do not infer a full record from these panels.

## Decision

Keep the original controls. Extendedcopy tied farbank on endpoints and grew one byte across Calgary. Modest grew one endpoint byte and tied on Calgary.
See the [measurements](../../research/experiments/2026-12-30-admission.md).
