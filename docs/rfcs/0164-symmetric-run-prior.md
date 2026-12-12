# RFC 0164. Center the empirical log-odds correction

RFC 0163's second trial used a symmetric half-count for each outcome. RFC 0157 instead assigns one quarter to zero and three quarters to one. The resulting nonzero log odds on unseen keys may hinder sharing across sparse contexts. Test an equal prior with the rest of LMJ3 fixed. Use a two-by-two comparison with update divisors 16384 and 32768 to separate the prior from slower adaptation.

Screen on three 4 MiB prefixes of the RFC 0157 windows. Measure the complete streams and verify restoration. Require the smallest pooled trial to improve on the original by at least 0.1% and test on the linker and schema pair. If it transfers there, validate it on full enwik9 with the same small-file dispatch as AUTO4. Keep every existing method readable. Require a smaller complete file and the 1 GiB limit for retention. Do not select any of these parameters using full-file outcomes.

## Decision

Reject the change. The best setting saved only 67 bytes on the pooled windows and missed the preset threshold. [Measurements](../../research/experiments/2026-12-12-prefix-experts.md)
