# RFC 0144. Predict an exact length from previous runs of the same symbol

The rank-model gains concern which byte comes next. Explore a different dependency in the BWT stream. For each symbol, the last 16 completed lengths may reflect a local period or repetition frequency that the baseline length model misses. The baseline uses the magnitude class of the previous length for this byte. Two histories can have that same class but give different probabilities to the exact next length.

Keep the ATS1 rank predictor and its length model unchanged. Replay its actual zero frequencies for the bits of each length, including magnitude and residual. Let P be their product for the observed length, n the number of earlier samples for the same byte (at most 16), d their distinct count and k the count equal to the observed length. Define the local likelihood relative to P as E=(k/P+d)/(n+d), with E=1 for an empty history. A two-state chain uses likelihood ratios 1 and (1+3E)/4. Start the hot weight at one half for each symbol and use the RFC 0138 transition. Compare immediate, smoothed (31/32) and fixed weights. Score all lengths, inserting each observation only after scoring it. All variants see the same inputs. Require a negative pooled excess against the retained length model on every RFC 0140 panel before considering a stream. Choose the passing update with the smallest window loss. The offline result is not an artifact measurement.

## Decision

| Panel | Immediate | Smoothed | Fixed |
|---|---:|---:|---:|
| Calgary | -369.5 | -318.5 | +1,153.6 |
| Transfer | -562.4 | -311.1 | +1,220.2 |
| enwik9 | -2,592.4 | -3,987.6 | +18,937.7 |
| Reserved | -462.0 | -408.2 | +381.4 |

These are ideal excess bytes against the original length probabilities. Advance smoothed trust under the window criterion. Reproduce with --exact-length. [Scores, input digests and resource measurements](../../benchmarks/reports/raw/2026-12-11-local-exact-length.tsv)
