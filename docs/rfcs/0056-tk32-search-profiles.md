# RFC 0056: Assign separate TK32 search budgets

- Status: General-purpose candidate misses the size gate
- Date: 2026-11-30
- Scope: Research encoder profiles
- Format change: None

## 1. Profiles

Use the 16-position, 1 MiB chain as the general-purpose candidate
and the 64-position, 8 MiB chain as the maximum-compression candidate.
In both profiles use one encoder pass. The position limit includes
the two ordinary candidates. The link window bounds chain history.
The general-purpose profile runs no transform search.

Both profiles write TK32. The same validated streaming decoder
reconstructs either stream. Its output limit, integrity check, and
history capacity follow the TK32 stream rules. The encoder's link
window says nothing about the maximum distance in the resulting
stream because the ordinary candidates can reach farther.

## 2. Test plan

Compare complete independent-file streams on Calgary and on the
Silesia reymont file. Use the recorded full enwik9 profiles as a
separate cross-check. Time each encoder once per input with no
selection search. Restore every stream byte for byte. Record
wall time, throughput, and peak process RSS in both directions.

Retain the general-purpose candidate if its complete size is
within 2% of maximum on Calgary, Silesia reymont, and enwik9.
Require at least 15% lower encode time on the matched reymont
screen and no larger than a 10% decode time regression there.
The enwik9 timings come from separate runs. Require exact
restoration and peak process RSS below 1 GiB on every new trial.

## 3. Result

The 16-position profile encodes Silesia reymont in 10.033 seconds,
41% below the maximum profile's 16.963 seconds. Its output is
2.057% larger there, which exceeds the 2% gate. The candidate
passes the remaining checks. Keep both existing research
commands available for controlled comparisons.

[Experiment report](../../research/experiments/2026-11-30-tk32-search-profiles.md)
