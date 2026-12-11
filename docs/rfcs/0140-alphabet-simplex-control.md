# RFC 0140. Compare with a classical three-expert adaptive mixture

RFC 0138 found that smoothing local-alphabet trust improved the screening score. Test whether a classical online mixture can explain the gain using exactly the same base rank probability, front byte and two alphabet histories. Use the same sorted input, warm-up, likelihood ratios and scoring events. The base is tensor-backed for all variants. This ablation concerns the alphabet layer alone.

Maintain three weights for base, short and long. Initialize each front byte to (5/8,3/16,3/16), the RFC 0138 prior. On a completed rank with relative likelihoods e=(1,S,L), predict R=sum(w*e). Set posterior u=w*e/R elementwise. Store w'=(31w+u)/32, with a fixed share of 1/256 of the initial distribution after smoothing to preserve positive mass. Compare with ATS1's screening model. Also measure a fixed-share Bayesian mixture of the same three pure experts, updating immediately with the same fixed share. Collect Calgary, RFC 0138 transfer and frozen enwik9 windows. Reserve ar, libsqlite3.so.0 and iso_639-3.json as an additional independent panel for all three models. Advance a new mixture to actual streams only if it beats the factorized model on all four pooled panels. Do not select or increase tensor rank from these scores.

## Decision

| Panel | Immediate minus factorized, ideal bytes | Smoothed minus factorized, ideal bytes |
|---|---:|---:|
| Calgary | +10,028.6 | -122.7 |
| Transfer | +7,694.5 | -0.6 |
| enwik9 | +118,202.0 | +7,504.6 |
| Reserved | +12,787.0 | +407.3 |

The smoothed classical mixture edged ahead on Calgary and the original transfer panel. It lost on the enwik9 windows and new reserved inputs. Neither update passed the artifact gate. These are ideal rank losses from the same probe invocation. Run RFC 0138 with --rank-probe simplex. [Scores and resource measurements](../../benchmarks/reports/raw/2026-12-11-alphabet-simplex.tsv)
