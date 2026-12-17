# RFC 0245. Preserve short-row selection in the size profile

LAG32 passed RFC 0244 but inherited the AUTO10 spreadsheet loss
against method 5. MIX12 already closes it. Combine the two decisions
without a trial encode. Require a new Calgary total below 660,803
bytes (over 0.5% below AUTO10), a new Canterbury total below the
341,360-byte MIX12 result, and a complete size win against method 5
on all 29 members. Preserve the 126 Calgary comparisons by input
digest. Require exact restoration, 1 GB per process and at most
1.25 times AUTO10 per file. Use the same guards on two 1 MiB
enwik9 windows and reserved /usr/bin/zip and /usr/bin/bzip2. Report
losses. Measure all three profiles for five rounds after a warm-up
on the two corpora. Keep the 1 GB bounded pipeline on full enwik9.

AUTO11 uses the RFC 0234 lag test once through 1 MiB inclusive.
Return MS12 for a qualifying lag through 56, RBC1 for longer
qualifying lags and FLW1 on regular lines otherwise. Use LG32
for all remaining small inputs. Delegate larger inputs to AUTO10.
Use the decoder for the stored method. Do not assign AUTO11
a wire identifier. Changing the data model on long inputs would
require separate testing. No new public stream.

## Decision

Retain AUTO11 for size research. It preserved the Calgary gain and
closed the spreadsheet gap. All 29 files beat method 5 on size. The
existing public CLI is unchanged. No new enwik9 size claim.
[Results and limitations](../../research/experiments/2026-12-17-lags.md).
