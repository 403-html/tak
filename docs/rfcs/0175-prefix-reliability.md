# RFC 0175. Calibrate prefix counts by context family

A pure count of two in a sparse word model can have different reliability
from the same count in an order-one model. PFX1 shares one log odds
mapping across all contexts. Test an online estimate conditioned on the
context index and count state. Retain the match and purity inputs.
Test learning-rate controls before attributing any gain to calibration.

Use book1 and obj2 for development. They exercise prose and binary code.
Use the first 2,000,000 bytes starting at decimal offset 500 million of
enwik9 to check direction on a longer stream with one reset. Screen
payloads before changing the format. Require a pooled improvement over
PFX1 and full artifacts below max6 on each Calgary member before
advancing the small-file policy. Reserve /usr/bin/readelf,
/usr/share/zoneinfo/zone.tab and /usr/share/common-licenses/MPL-2.0.
Reject any transfer file over 1.25 times control, any restoration error
or more than 1 GiB per process. Report transfer losses. No new tensor
rank or stable identifier. Do not infer the full enwik9 result.

## Trials and decision

For a-D-R use the PFX1 features and increase the slot cap to 2^24.
D is the gradient divisor. R=0 disables calibration. Otherwise store
a frequency times 4096 per key index and 12-bit state. Initialize
from the inverse of the state's log odds. After each decision add
floor((target−frequency)/2^R) in these units with target 2^24 for
zero and zero for one. Read the high bits clamped to 1 through 4095
before stretching. Read all inputs before updating. Keep purity.
At divisor 32768 and shift six calibration helped obj2 but hurt book1.
The pooled result was larger than the uncalibrated alternative.

For r-A-B-C-D-T use stock PFX1. For the four weight rows in RFC 0163
order use divisors two raised to A,B,C,D respectively. Double a row's
divisor from its 2^T-th update onwards. This did not close the book1 gap.
Reject both changes. [Screens](../../research/experiments/2026-12-14-wrap.md)
