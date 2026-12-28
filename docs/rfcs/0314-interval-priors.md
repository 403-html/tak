# RFC 0314. Condition sparse interval priors on broader evidence

At each rank split the mixer adds half an observation per side to
each of twenty histograms. When both counts are zero, this predicts
equal mass even at a very uneven split. RFC 0310 instead summed
normalized rates with little smoothing. Is the additive result partly
a correction for the fixed prior?

Compare four alternatives on every live rank bit. Use a single prior
observation from the 256-run histogram, the 65,536-run histogram,
or the incoming model frequency. For the two frequency histograms
use the original half-count rule to obtain the prior. As a fourth arm
keep the equal prior and cut its total mass to one eighth.
Leave all observations, dimensions, updates and resets intact.

Use RFC 0308 gates. Require 950 fewer pooled bytes on the three
development windows and two wins. Only advance the smallest passing
arm to the existing endpoints and Calgary. Require both endpoints
and Calgary to shrink, no file above 1.25 times control, exact bytes,
a decimal GB per process and at most 25% extra pooled decode time.
Do not promote based on these development screens.

## Decision

Reject. Every prior increased the total compared with DH01.
See the [report](../../research/experiments/2026-12-28-priors.md).
