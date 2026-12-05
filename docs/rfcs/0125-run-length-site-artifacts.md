# RFC 0125. Code run-length magnitude with site history

RFC 0124 isolated a dependency on the previous rare outcome at the same confidence bin and front byte. Intervening visits to other sites can separate these decisions. Keep the two-state tensor chain and change only the fine calibration slot for run-length magnitude. Use TCH9 as the original-history control and a smoothed adaptive mixture with identical site information as the classical control.

Use TCH9 framing with distinct research magic RLC1 for the chain and RLS1 for the smoothed update. Follow RFC 0119 for all decoding operations except fine slot selection in family 2. At block start clear 26 × 256 bytes. For a family-2 decision read byte (256 × bin + front). Use slot 2 × (family history modulo 2) + that byte. After decoding, replace the byte with the rare-outcome indicator. Keep the two family history bits for the weight lane. RLS1 uses the TCS9 weight update. The decoder derives all state from prior bits.

## Prospective artifact gate

Compare complete files on Calgary (all 18), three 16 MiB enwik9 windows at 100, 500 and 900 million bytes, and a frozen Debian panel (/usr/bin/cut, Paper/struc.pgm, DejaVuSansCondensed-Oblique.ttf). Compare panel totals against both controls. Permit at most one byte of growth against TCH9 on any fresh file. Require exact restoration, decoder peak below 1 GiB and positive pooled savings in every panel. Stop rollout if any gate fails. On success verify full enwik9 and recompute Calgary per-file selection. Retain the single-pass timing and both operation peaks. This is a feasibility screen.

## Decision

The complete-file gate passed. Retain the run-length site context for the local-alphabet experiment.

[Complete artifacts and measurements](../../research/experiments/2026-12-05-local-alphabet.md)
