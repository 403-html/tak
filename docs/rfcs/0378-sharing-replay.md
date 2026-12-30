# RFC 0378. Confirm the copy and memory trade-offs

Freeze RFC 0376 farbank after the transfer screen. Include
the smallest RFC 0377 allocation only if it passed development
and both transfer panels. Compare against RFC 0372 micro.
Check all original hashes, then reuse the encoded streams.
Run one warm-up and five measured passes per panel. Start with
micro then farbank then the optional short arm. Rotate left
one place after every pass. Keep the RFC 0374 limits and
verify every restored byte.

Require a median time within 10% of micro and at least three
of five paired times within that limit on each panel. For
the memory arm also require lower maximum decoder RSS on
every panel and at least half the table allocation saved.
Record failures. This tests pilot decoding only. Require a
separate full validation before any full-record claim.

Decision. Retain both pilot options. Slimshort reduced measured
decoder RSS by 124–316 KiB. Farbank passed the time gate with a
2.8% higher Calgary median. See the [report](../../research/experiments/2026-12-30-sharing.md).
