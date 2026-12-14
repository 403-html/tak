# RFC 0190. Do longer prefixes favor sorting?

RFC 0188 changed both the extent and the input. Take the first 4 MB
and 16 MB of the exact 64 MB region from offset 300,000,000. Reuse
the 64 MB endpoint. Compare RFC 0189 wide with RMG1, one block per
complete stream, including framing. Require exact restoration under
1 GiB per process. If savings fall below 12% on the long prefix,
reject unchanged wide for longer tests. A decline across nested
prefixes cannot by itself rule out a change in content within the
region. Keep the 100 million region as a second development control.

## Decision

Reject unchanged wide. Savings declined from 13.90% to 12.81% to
11.14% over 4, 16 and 64 million bytes respectively. Even the same
region does not sustain the 12% threshold.
[Measurements](../../research/experiments/2026-12-14-nested.md)
