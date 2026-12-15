# RFC 0204. Fit the speed profile below 32 MiB on Calgary

## Hypothesis

The 0203 three-row model cleared all 126 size comparisons in
screening. Most of its memory is tree storage. Cut that limit
from 2^21 to 2^20 trees for direct and wrapped CAL12 only.
Test this alone, then bound the correction tables too. Share
hash buckets in the two byte-history rows. Retain the five-bit
error history. Use 8192, 8192 and 8192 rows with offsets 0,
8192 and 16384. Keep all other operations unchanged.

Require all 126 strict Calgary wins, lower total than LEAN12,
peak RSS at most 32768 KiB for both directions and the RFC 0202
transfer and speed limits. Use complete artifacts and exact
restoration under the original 1 GB cap. Test the reduced tree
arm as an ablation. If compact calibration fails, keep the 0203
result separate. Do not select a profile per member.

## Decision

Both variants met the size gate and failed the memory gate.
The compact arm peaked at 33,880 KiB. See [measurements](../../research/experiments/2026-12-15-calibration.md).
