# RFC 0151. Carry a repeat-length regime across symbols and magnitude bits

A block-sorted neighborhood may contain consecutive short or long runs across different front bytes. RFC 0113 treated errors in separate confidence bins. Test a single hidden state that persists through all magnitude bits of a run and is shared by the next run regardless of its symbol or confidence. Keep the exact-length expert, all existing probabilities and every residual bit. For each magnitude zero-probability p, use odds doubled under the short regime and halved under the long regime. Freeze symmetric odds factors (2 and 1/2). Update the two-state posterior after each bit, transitioning only once per run. Compute the transition w'=1/512+(510/512)w.

Compare the carried state with resetting its prior to one half at every run, and with storing (31 old+transitioned)/32 across runs. Both controls see identical emissions and all prior bits. Score against actual PJC1 integer probabilities before coding. Freeze the four RFC 0146 panels. Require lower loss than the unchanged base, reset and smoothed control on all four before artifact validation. Test two untouched files, /usr/bin/as and /usr/share/gdal/gml_registry.xml, as a separate panel with the same gate. Record every outcome.

## Decision

| Panel | Carry | Reset | Smooth |
|---|---:|---:|---:|
| Calgary | +3,786.5 | +2,624.0 | +1,319.2 |
| Transfer | +2,572.8 | +2,045.5 | +1,025.6 |
| Reserved | +2,158.3 | +1,578.4 | +741.7 |
| enwik9 | +50,883.0 | +25,518.9 | +15,090.0 |
| New | +591.8 | +742.9 | +279.1 |

These are ideal excess bytes over the existing PJC1 magnitude frequencies. Reject the common repeat-length regime. Run --magnitude-regime. [All scores](../../benchmarks/reports/raw/2026-12-11-magnitude-regime.tsv)
