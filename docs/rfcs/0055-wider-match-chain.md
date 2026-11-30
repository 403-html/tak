# RFC 0055: Test a wider TK32 match chain

- Status: Full enwik9 validation complete
- Date: 2026-11-30
- Scope: Encoder search
- Format change: None

## 1. Hypothesis

The RFC 0053 chain stops at 64 positions or 1 MiB of history.
On a long stream, a few recent occurrences of an eight-byte key can
hide a longer occurrence just beyond 1 MiB. An 8 MiB link window can
recover that match without changing the probe cap. Ordinary
candidates can already reach farther than 1 MiB. This experiment
tests deeper alternatives at those distances.

Use the same 64 probes, first-longest choice, early stop, and
parser costs. The fixed link ring grows from 4 MiB to 32 MiB.
The parser still emits existing TK32 match lengths and distances.
Both ring sizes are within the existing 64 MiB distance limit.

## 2. Trial plan

Compare the RFC 0053 profile with the 8 MiB variant on two raw
8 MiB enwik9 windows at byte offsets 124999680 and 624951296.
Use the independent Silesia reymont file as a transfer check.
No transform is applied. Measure one run in each arm per file.
Charge every byte of the complete TK32 stream. Record wall time,
peak process RSS, and digests. Verify every restoration byte for byte.

Advance to full enwik9 only if the two windows together save at
least 0.25%, reymont saves bytes, and all trials restore exactly
with peak process RSS below 1 GiB. Retain a full-stream candidate
only if it saves bytes against the verified RFC 0053 result,
restores all bytes, and stays below the same memory limit.

## 3. Screening result

The wider chain saves 27,106 bytes (0.589%) across the two
enwik9 windows and 14,789 bytes (1.095%) on Silesia reymont.
All six streams restore exactly and meet the memory limit.
The candidate advances to full enwik9.

## 4. Full enwik9 result

The 8 MiB chain produces a 237,012,080-byte TK32 stream. It
saves 2,450,887 bytes (1.023%) against RFC 0053 and restores every byte exactly.
Retain the 8 MiB chain as the enwik9 research profile.

[Experiment report](../../research/experiments/2026-11-30-wider-tk32-match-chain.md)
