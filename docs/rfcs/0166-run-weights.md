# RFC 0166. Conditional weight rows for sorted runs

## Hypothesis

The reliability of the existing run predictors varies with the recent
run history and the current symbol. A single weight row per decision
group averages over those differences. Add zero-initialized corrections
indexed by recent history, symbol or confidence. Compare against LMJ3
at 20829ee, keeping its joint predictor, sorting and resets fixed.

## Gates

Screen three 4 MiB enwik9 windows at decimal offsets 100, 500 and 900
million and the RFC 0164 linker and schema pair. Require 0.1% pooled
window savings before full validation. Reserve a separate binary and
text panel for transfer. Reject any restoration failure. Count complete
files including metadata and keep the 1 GiB per-process cap. Require
a strict full enwik9 win over ZPAQ method 5 and retain the Calgary win
with one automatic policy before claiming M2d.

## Trials and decision

For each RFC 0157 group add a second zero-initialized row indexed
by one of f, h mod 256, floor(p/128), or g respectively. Here p is
the original zero frequency. Sum corresponding weights before the
dot product and apply the same update to each row with divisor 32768
instead of 16384. Allocate 16384 rows and use index 32 + 512 group +
key for the additional row. Groups reach at most 31 and keys at most
255. This is a local model experiment. The base model is unchanged.

Reject all four. The best setting, g, saved 511 bytes across the
windows and added two bytes on the linker and schema pair.
[Measurements](../../research/experiments/2026-12-13-rank-boundaries.md)
