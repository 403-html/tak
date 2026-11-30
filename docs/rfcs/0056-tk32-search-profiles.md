# RFC 0056: Assign separate TK32 search budgets

- Status: Shared decoder accepted, general-purpose candidate experimental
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


## 4. Shared decoder screening

Test whether clearing only populated groups when a variable-order row
is replaced speeds decoding either profile. A group contains 16
nonnegative counts. Its total can be zero only if each count is zero.
This changes which zero writes the model performs and leaves every
frequency, integer range, and bitstream field equivalent.

Freeze both profile artifacts on reymont and the first 8 MiB RFC 0055
enwik9 window with the original build. Measure the original and
candidate decoders on those same streams with one warm-up and five
paired repetitions per stream. Alternate order. Include streaming
comparison in measured time and verify every output. Require candidate
encoders to reproduce the frozen streams byte for byte.

Accept only if peak RSS stays below 1 GiB, each input's sum of median
decode times improves by at least 3%, and no individual profile's
median is more than 2% slower. Verify the full retained enwik9 stream
with the candidate decoder if the screen passes.

## 5. Shared decoder screen result

The candidate reduces the sum of median decode times by 12.8% on
reymont and 20.2% on the enwik9 window. Each profile improves.
Every decode restores exactly and the candidate encoders reproduce
the frozen streams byte for byte. Advance to full enwik9 decoding.

## 6. Full enwik9 verification

The optimized decoder restores both frozen enwik9 streams
byte for byte under the original output limit. Retain the
shared decoder optimization. The encoder budgets and TK32
syntax remain as measured in the profile screen.

[Experiment report](../../research/experiments/2026-11-30-tk32-search-profiles.md)
