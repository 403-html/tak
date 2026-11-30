# RFC 0072: Confirm direct history-ring timing and wrap behavior

- Status: Rejected at confirmation and pooled speed gates
- Date: 2026-11-30
- Scope: Benchmark confirmation
- Format change: None

RFC 0071 misses the slowdown cap on one stream by about
0.6 percentage points and improves summed medians on both
inputs. Repeat the frozen control, candidate, and artifacts
with the same alternate-order protocol and output limits.

Apply the RFC 0071 gates independently to the fresh five-run
medians and the pooled ten-run medians. Exclude both warm-up
rounds. Preserve the initial result and record binary digests.
Require both screens to pass before retaining the candidate.

The four frozen artifacts fit within 64 MiB, so the screens
establish growing-window performance. If both pass, verify
wrap and eviction on a byte-for-byte full enwik9 decode.
Record that decode's wall time and peak RSS as single-run data.

## Result

Fresh summed medians rise 5.670% on reymont and 11.672%
on enwik9. Pooled summed medians fall 1.221% on reymont
and 4.048% on enwik9. The pooled 64-probe enwik9 stream
slows by 3.750% and exceeds the cap. All 96 decodes restore
exactly. Candidate encodes match the frozen streams in both
screens. Reject the ring at confirmation.

[Experiment report](../../research/experiments/2026-11-30-tk32-direct-history-ring.md)
