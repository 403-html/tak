# RFC 0315. Test direction and support of adjacent run evidence

RFC 0313 suggests that two recent symbols give useful evidence about
the next symbol after sorting. If the symbols share a neighborhood,
the reverse transitions may also help. A final-bit test misses the
choice between two groups of likely symbols.

Keep RFC 0310's additive input and integer scaling. For each of the
last three rank suffix decisions sum rates over each half of the
current interval. Test forward edges, reverse edges, and their mean.
Use the same source exposure for both directions. In a contiguous
run path the incoming and outgoing totals differ by at most one.
Also test the mean at the final decision alone. Compare with RFC 0310
and DH01. The largest interval has eight symbols. No new history,
transmitted tables or persistent identifiers are needed.

Freeze the RFC 0314 gates, including the 950-byte minimum against
DH01. Reject any reconstruction error. Screen on development before
running transfer panels. The extra pair lookups may cost decode time.

## Decision

Reject. Both directions saved 619 bytes, short of the 950-byte gate.
See the [report](../../research/experiments/2026-12-28-priors.md).
