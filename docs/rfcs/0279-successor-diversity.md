# RFC 0279. Estimate novel successors from local diversity

A high number of distinct successors can make a short
conditional histogram overconfident. In the first three
RFC 0171 pair windows, count how many symbols appear and
how many appear once. Does reserving escape mass based on
either count improve unseen-rank decisions? A changed estimate
can leave the fixed expert interval in RFC 0277.

Compare both counts with constant backoff to the same broad
distribution. Augment rather than remove the existing estimates.
Keep the existing selector. Require 0.1% fewer pooled bytes
on the RFC 0271 windows and a win over constant backoff.
Require both transfer panels to shrink to proceed. Preserve
exact decoding, the decimal GB limit and Calgary dispatch.

## Decision

Reject. Fixed backoff saved 71 bytes. Counting distinct or
once-seen successors instead added 34 or 44 bytes over
the original. See the [report](../../research/experiments/2026-12-21-regime.md).
