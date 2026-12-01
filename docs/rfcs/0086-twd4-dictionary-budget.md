# RFC 0086: Screen smaller two-byte dictionaries

- Status: Both limits rejected at size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: None

RFC 0084 gives 32 words one-byte codes and fills up to 223 further
slots with two-byte codes. Less frequent substitutions can make
the input shorter while breaking useful TK32 matches. Test total
entry limits of 96 and 160 with the same TWD4 palette and scores.
The control is frozen TWD4 at 255 entries. Neither the stored
header nor the decoder needs to know the encoder limit.

Run both arms on the RFC 0084 windows and held-out Silesia files.
Advance only if one fixed limit saves at least 0.25% on pooled
enwik9 against RFC 0083 TWD3, improves on frozen TWD4 in
aggregate, and improves at least one held-out file against the
previous selected artifact. Verify every output and require peak
process RSS below 1 GiB. Keep previous choices for ties and
regressions. Charge the complete wrapper and all decoder metadata.
If both limits pass, advance only the smallest pooled result.

## Result

The 96-entry and 160-entry limits add 35,448 and 17,092 bytes
on the pooled windows versus the full TWD4 dictionary. Both
also lose against the prior held-out selections. All eight
streams restore exactly. Do not start a full encode.

[Experiment report](../../research/experiments/2026-12-01-twd4-dictionary-budget.md)
