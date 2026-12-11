# RFC 0138. Track alphabet reliability separately from memory length

MSC1 always allocates three eighths of its initial rank mass to two local alphabets. Recent ranks can stay outside both alphabets for several visits to a front byte, or repeatedly land inside them. RFC 0137 reset the transform to switch models. Test whether a second binary state can track this continuing dependence without a reset. Keep the existing short versus long state. Add a cold state that uses the base and a hot state that uses the local distribution with probability 3/4. Use the product of the two prior distributions and project the posterior back to its two marginals after each rank. This is a factorized two-site probability model. It has a classical Bayesian interpretation.

Freeze the RLC1 base and 16/256 windows. Begin both binary weights at one half per front byte. Let S and L be the two local symbol likelihoods relative to the base, w the long probability and h the hot probability. With an empty eligible window use likelihood ratio one. Set A=(1−w)S+wL and R=1−3h/4+3hA/4. The posteriors are h(1+3A)/(4R) and w(1−3h/4+3hL/4)/R. Apply the RFC 0134 symmetric transition to both marginals. Compare immediate hot-weight updates with 31/32 smoothing on exactly the same observations. Update the long weight immediately in both. Fixed h=1/2 recovers the RFC 0134 timescale screen. Score whole ranks offline before writing a stream.

Require a lower pooled loss than fixed trust on Calgary, the three frozen enwik9 windows, and the five RFC 0136 transfer files. Freeze two additional transfer inputs, /usr/bin/readelf and /usr/share/common-licenses/MPL-2.0. Advance the best passing update on the frozen windows only if it also beats fixed trust on this additional panel. Report both updates. A full stream must carry its profile identifier, restore exact bytes and meet the 1 GiB process limit.

## Offline decision

Excess ideal bytes relative to fixed trust on the same ranks follow.

| Panel | Immediate | Smoothed |
|---|---:|---:|
| Calgary | -19.2 | -2,110.5 |
| enwik9 | -26,898.1 | -39,570.8 |
| Transfer | +1,571.5 | -1,037.9 |
| Reserved | +1,141.8 | -589.4 |

Advance the smoothed update. It passed all four panels. Immediate updates lost on both transfer panels. Run the RFC 0134 probe with --rank-probe trust on the named inputs. Floating-point log loss is diagnostic only. [Scores, input hashes and scorer costs](../../benchmarks/reports/raw/2026-12-11-alphabet-trust-offline.tsv)
