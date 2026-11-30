# RFC 0068: Confirm the TK32 match update measurements

- Status: Accepted after full enwik9 verification
- Date: 2026-11-30
- Scope: Benchmark confirmation
- Format change: None

RFC 0067 misses the per-stream slowdown cap on one of four
streams. Its summed medians improve on both inputs. The
miss is 0.48 percentage points beyond the cap. Test whether
that result repeats on the same binaries and artifacts.

Run a fresh warm-up and five paired timed repetitions of
each stream. Freeze the candidate, control, artifact SHA-256
digests, and measurement order. Preserve the initial result.
Apply the RFC 0067 speed and exactness gates to the new
screen and to the combined ten measured repetitions per
arm. Both evaluations must pass before accepting. Exclude
both rounds of warm-ups from the pooled timing. Verify
full enwik9 after both evaluations pass.

## Result

The repeat passes every gate. The summed medians fall 2.183%
on reymont and 5.750% on enwik9. The pooled median sum falls
3.327% on reymont and 8.080% on enwik9. All four pooled
medians improve. All 96 decodes restore exactly. The original
and repeat artifact and binary digests match. The full enwik9
stream also restores exactly. Retain the RFC 0067 match update.

[Experiment report](../../research/experiments/2026-11-30-tk32-match-update-path.md)
