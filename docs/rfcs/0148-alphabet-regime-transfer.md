# RFC 0148. Transfer local regime evidence across successive front bytes

Consecutive sorted runs have different front bytes but can occupy the same neighborhood. A front-specific posterior can therefore be stale when the neighborhood changes between visits. Before scoring each rank mix its stored joint table with the posterior stored after the preceding scored rank. Freeze the shared fraction at one quarter. Update the selected front using this mixed prior and the RFC 0146 update. Save its resulting table for the next rank. No new tensor dimension is needed.

Compare immediate sharing with front-only, pooled-only, and the same one-quarter weight on a posterior delayed by 64 scored ranks. Initialize the shared and delayed tables uniformly. Also test product projection with identical immediate sharing. Require immediate sharing to beat front-only, pooled-only and delayed sharing on all RFC 0146 pooled panels before integer validation. Compare the projected control separately. Select no weight using test scores.

## Decision

| Panel | Immediate | Pooled | Delayed | Projected immediate |
|---|---:|---:|---:|---:|
| Calgary | -2,679.5 | -3,194.7 | -1,012.0 | -2,595.6 |
| Transfer | -1,927.4 | -2,977.2 | -579.8 | -1,832.6 |
| Reserved | -1,717.5 | -3,571.1 | -531.9 | -1,675.3 |
| enwik9 | -27,325.5 | -27,777.0 | -11,064.5 | -27,174.9 |

Values are ideal bytes relative to the front-only joint predictor. Immediate sharing failed the pooled-only gate. Pooled-only improved on front-only across all panels. Test this simpler control prospectively on additional transfer files with complete artifacts. [Raw scores and costs](../../benchmarks/reports/raw/2026-12-11-regime-transfer.tsv)
