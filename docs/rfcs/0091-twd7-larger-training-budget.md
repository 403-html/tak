# RFC 0091: Double the TWD7 training budget

- Status: Retained for maximum-compression research selection
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: None

RFC 0090 combines 96 one-byte codes with distributed training.
Its 8 MiB sample sees half of each development window. Test
whether a 16 MiB distributed sample improves the selected
dictionary and palette enough to pay for the extra training.
Keep the same scoring, counts, output format, code limits and
wide-chain TK32 encoder. Use 256 blocks or the whole input if
shorter. Spread the 256 blocks under the RFC 0088 rule.

Compare against the frozen RFCs 0088 through 0090 arms on
both enwik9 windows and Silesia Dickens and Samba. Require
at least 0.10% pooled savings on the windows relative to the
TWD6 prefix and an improvement over RFC 0090. At least one
held-out input must improve over its smallest previous trial.
Charge every artifact byte, verify every restoration and keep
peak process RSS below 1 GiB. Keep previous selections on
ties or regressions. Only then run full enwik9.

## Result

The candidate saves 9,576 bytes (0.109%) on pooled enwik9
windows against the TWD6 prefix and 1,713 over RFC 0090.
Dickens and Samba each beat the smallest prior trial.
All four streams restore exactly and meet the memory cap.
Advance to one full enwik9 encode.

## Full enwik9 verification

The candidate produces a 229,777,399-byte artifact and saves 281,463 complete bytes (0.122%)
against RFC 0087. All 1,000,000,000 bytes restore exactly.
Peak process RSS is below 1 GiB for each stage.
Retain the TWD7 candidate for maximum-compression research selection.

[Experiment report](../../research/experiments/2026-12-01-twd7-larger-training-budget.md)
