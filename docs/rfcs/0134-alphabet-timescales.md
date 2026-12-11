# RFC 0134. Switch between two local alphabet timescales

Two identical recent run pairs can occur after an abrupt change of alphabet or deep inside a stable region. The previous 16 runs may describe the changed region well while 256 runs may give better counts in the stable region. Test whether a two-state chain can infer this regime on visits to the same front byte. Keep tensor rank two.

Freeze the RLC1 base and the RFC 0130 whole-rank likelihood-ratio scorer. For each window exclude the current front byte. For the observed rank let P be its base probability and H its eligible count fraction. The emission likelihood ratio is 5/8 + 3H/(8P). Use ratio one when a window has no eligible count. Mix the 16- and 256-run emissions using the RFC 0126 transition. Measure fast posterior and 31/32 smoothed posterior with identical counts, initialization and lanes. Also measure each window alone and an equal mixture. Compare against the original 64-run smoothed alphabet replay. Length probabilities cancel in each difference.

Screen all Calgary members and the three frozen 16 MiB enwik9 windows at 100, 500 and 900 million bytes. Reserve the ls executable, zone1970.tab, DejaVuSansMono.ttf and the RFC 0133 noise control as a transfer panel for this model. Require lower pooled prequential loss than the matched smoothed update and the original smoothed alphabet in every panel before artifact validation. Record all cells on failure. No new stream profile.

## Decision

Advance to complete artifact validation. Each cell below sums excess prequential loss against RLC1 and divides by eight. Negative values favor the candidate. Ranks are scored from probabilities available before the symbol. The timescale scorer includes every rank after the first. A neutral event contributes zero.

| Panel | Chain | Smooth | Short alone | Long alone | Equal mixture | Retained 64-run control |
|---|---:|---:|---:|---:|---:|---:|
| Calgary | -15,972.7 | -15,233.8 | +279.8 | -10,251.4 | -13,452.2 | -12,453.6 |
| Transfer | -3,455.3 | -2,841.1 | +8,619.2 | -3,249.0 | -1,306.8 | -1,777.2 |
| enwik9 | -218,272.1 | -208,959.8 | -39,885.7 | -174,837.8 | -182,667.1 | -184,445.2 |

Use the RFC 0133 host, Rust and libsais build. Compile the model with --cfg disagreement_probe and the RFC 0133 optimization flags. Run benchmarks/runners/disagreement_probe.py LIBRARY PROBE INPUT --rank-probe timescales or alphabet. For enwik9 add --offset OFFSET --bytes 16777216. Pin each scorer to one CPU with the 1 GiB limit in the wrapper. Each input passed inverse BWT verification. The recorded wall and CPU seconds and peak KiB cover the scorer, excluding sorting. Single-run times do not measure decoder throughput. [Case scores, resource measurements and input hashes](../../benchmarks/reports/raw/2026-12-10-alphabet-timescales.tsv)
