# RFC 0370. Repeat the half-table decoder comparison

RFC 0369 paired missed its endpoint time gate despite identical
aggregate size. Is the slowdown reproducible? Keep that failed
result. Freeze both binaries. Compare dense and paired on the
same development windows, endpoints and Calgary members. Encode
each once, verify the recorded hash and reuse the artifact.
Alternate order each pass starting with dense. Warm up once,
then measure five passes per panel. Verify every output byte.

Use the same clock, memory limits and worker count. Require
the RFC 0369 memory and size gates, at most 10% median total
decode time growth on each panel and no more than 10% growth
in at least three paired passes per panel. Retain only as a
research option for lower memory. Do not select a new size
record, change a stream or override the single-pass result.

Decision. Retain paired for memory research. All 15 pairs met the time limit.
See the [report](../../research/experiments/2026-12-29-paired.md).
