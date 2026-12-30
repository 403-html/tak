# RFC 0388. Measure the full decoder build on small streams

RFC 0387 used ordinary native builds. Full validation uses one
code generation unit and fat link-time optimization for decoding.
Does deep stay within the RFC 0382 time limit against dense with
these same settings on both sides? Keep the existing native
encoders and reproduce every RFC 0387 stream hash. Change only
decoder compiler options. No model or format change.

Use one warm-up and five alternating passes on each RFC 0387
panel. Require exact output, at least 1 MiB lower decoder peak
RSS, median time within 10% and at least three paired times
within 10% on every panel. Stop if any gate fails. Compare
within this run. Do not attribute differences across runs to
the compiler alone. A full record requires full validation.

## Decision

Advance the frozen build to full validation. Fourteen of 15
pairs stayed within 10%. All three medians and memory peaks
passed. See the [report](../../research/experiments/2026-12-30-capacity.md).
