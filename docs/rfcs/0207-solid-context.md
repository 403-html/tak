# RFC 0207. Test direct prediction on mixed multi-megabyte inputs

## Hypothesis

FAST12 switches from direct prediction to sorting at 1 MiB.
A stream of small files can cross that threshold while retaining
the word, record and byte dependencies that favor direct prediction.
Test full Calgary and Canterbury member sequences in lexical order.
Include each name and length in the shared input. Use byte streams
only. No member boundary is supplied to the model.

Compare automatic FAST12, forced direct FAST12 with its existing
block resets, a continuous 4 MiB version and single-worker ZPAQ
method 5. Include xz -9. Keep the existing raster exception for
automatic profiles. Require smaller complete output than FAST12
and method 5 on both sequences before selecting a candidate.
Record every failure, one warm-up and five rotating measured
runs for a successful design. Require exact restoration, bounded
memory under 1,000,000,000 bytes per process and no transfer
file above 1.25 times FAST12. Reserve the system libc and the
Python standard library zipfile and email package sources for
transfer. Check independent Calgary and Canterbury files too.
Keep the small-file and enwik9 routes unchanged. Use private
builds until the prediction rules are selected.

## Decision

Reject the fixed switch as a general rule for mixed inputs. Continuous
prediction beat resets on both sequences but lost on Canterbury to method
5. Continue with 0208.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
