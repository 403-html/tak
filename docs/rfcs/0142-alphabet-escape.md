# RFC 0142. Discount uncertain local alphabets by their diversity

Local rank counts can be unreliable even when the previous visit to the same front byte predicted well. High diversity in a small window leaves probability mass on symbols that have not appeared. Estimate this dependence from distinct-symbol counts, which can differ for histories with identical final runs. Use Witten–Bell interpolation on each local alphabet before the RFC 0138 trust update. The classical comparator sees the same discounted short and long emissions. Tensor rank and window sizes remain fixed.

Exclude the front byte. Let n be the number of eligible occurrences and d the number of distinct eligible symbols. Replace each local likelihood ratio E with (nE+d)/(n+d). Use one for an empty eligible window. The backoff distribution is the existing RLC1 rank model. Compare discounted and original factorized updates on all four RFC 0140 panels. Also score the smoothed classical three-expert mixture on identical discounted inputs. Require lower pooled factorized loss than the original on every panel before coding. Run a second preregistered ablation that discounts only the 16-run window, where each extra occurrence changes the estimate most. Choose the passing variant with the smaller pooled window loss. Do not extrapolate scores to complete enwik9 bytes.

## Decision

| Panel | Discount both minus original, ideal bytes | Discount short minus original, ideal bytes |
|---|---:|---:|
| Calgary | -451.8 | -487.6 |
| Transfer | -371.8 | -183.1 |
| enwik9 | -3,957.0 | -4,405.4 |
| Reserved | -359.2 | -112.1 |

Both passed. Advance short-only discounting under the frozen window criterion. Reproduce with --rank-probe escape and short-escape respectively. [Scores, matched classical controls and scorer costs](../../benchmarks/reports/raw/2026-12-11-alphabet-escape.tsv)
