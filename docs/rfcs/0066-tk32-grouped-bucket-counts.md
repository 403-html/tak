# RFC 0066: Group adaptive bucket counts

- Status: Rejected after final-build speed check
- Date: 2026-11-30
- Scope: Shared adaptive distribution
- Format change: None

The adaptive block and bucket distributions scan individual
counts for a cumulative range or symbol. Keep running totals
for groups of eight adjacent counts. Skip whole groups during
symbol lookup and sum whole groups before the partial prefix
when encoding. Rebuild group totals during count rescaling.

Keep the original positive symbol counts, iteration order
within each group, and round-up halving rule. The group totals
are derived from the existing counts. All distributions in
this path have at most 32 symbols. The total of each group is
at most 16,384 and fits in u16.

Use the four frozen RFC 0056 artifacts and the RFC 0061 control.
Run one warm-up and five paired measurements per stream. Require
exact byte comparison, byte-identical encodes, positive savings
in the sum of decode medians on both inputs, at least 2% overall,
no stream more than 2% slower, and peak RSS below 1 GiB.
A passing candidate advances to the full retained enwik9 stream.

## Result

The preliminary sum of decode medians falls 4.334% on the enwik9 window
and 3.201% on reymont. Each of the four streams improves.
All 48 decodes restore exactly and the candidate encoders
reproduce the frozen streams. A lint fix changes the release
binary. Run the same screen with the checked conversion.
The 16-probe enwik9 stream then slows by 8.0% and exceeds
the individual cap. Reject the candidate before full enwik9.

[Experiment report](../../research/experiments/2026-11-30-tk32-grouped-bucket-counts.md)
