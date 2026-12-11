# RFC 0153. Learn where local transition counts should influence the long alphabet

RFC 0152 found different results across file types. Within one file, a front byte can have regular successors while another byte has none. Test a latent gate z per front, initially 1/2, controlling the conditional versus marginal long distribution. This adds one scalar per front and leaves one pooled joint regime per arm. Charge no file name or unobserved successor to the predictor.

Use the same short and conditional likelihood ratios as RFC 0152. Before the joint update compute the total rank likelihood under each alternative with the current four-cell prior. Call these U and C. Predict R=(1−z)U+zC and update the joint prior with the corresponding interpolated long emission. The posterior of z is zC/R. Compare its immediate fixed-share transition (1+510*posterior)/512 with 31/32 smoothing of the transitioned posterior. Also score immediate and smoothed versions using a single global gate. All four models own their own joint state. Compare to the uniform pooled model and the fixed half interpolation using identical symbols and windows. Require lower pooled loss than both fixed controls on every RFC 0152 panel. Advance the passing rule with the smallest enwik9 window loss. Confirm on the as/GDAL registry panel before creating an integer profile. Run-length probabilities and transform remain fixed.

## Decision

| Panel | Fixed half | Front chain | Front smooth | Pooled chain | Pooled smooth |
|---|---:|---:|---:|---:|---:|
| Calgary | -309.8 | -1,574.0 | -1,215.9 | -1,748.0 | -1,581.7 |
| Transfer | -2,576.3 | -3,558.9 | -3,087.6 | -3,887.6 | -3,660.5 |
| Reserved | -266.1 | -1,519.4 | -1,217.5 | -1,586.8 | -1,408.0 |
| New | -180.9 | -204.5 | -191.9 | -241.9 | -206.5 |
| enwik9 | +396.8 | -15,727.7 | -13,998.5 | -17,748.1 | -16,321.9 |
| Confirm | -470.4 | -721.0 | -576.8 | -963.7 | -806.2 |

All differences are ideal bytes relative to the uniform pooled joint predictor. Selected rule: pooled chain. Reproduce with --rank-probe successor-gate. [Matched per-case scores and scorer costs](../../benchmarks/reports/raw/2026-12-11-successor-gate.tsv)
