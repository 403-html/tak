# RFC 0181. Does the direct advantage survive longer training?

## 1. Hypothesis

The three 2 MB direct screens beat independently sorted payloads.
A larger sort also sees more neighbors. A direct table can lose that
advantage once collisions drive out sparse contexts. Measure both on
16,000,000 bytes starting at offset 100,000,000. This overlaps a
development slice. Hold back the 500 and 900 million regions from the
16 MB pilot. Do not extrapolate the result to all enwik9.

## 2. Controls

Use RMG1 with one piece as the sort control. Use PFX1 lifted to one
block without changing the model, with the old cap and with 2^24
slots. Repeat the latter with the RFC 0176 rate-six calibration at
12/16 strength and mixer divisor 16384. Compare complete single-block
bytes, memory and elapsed costs. This is a private framing test. Do not
allow the larger extents in the checked-in PFX1 decoder. Require exact
restoration and at most 1 GiB per process. Require at least 12% savings
relative to the local sort to test longer training. This is a necessary
screen chosen for the current 12% target gap. It is not sufficient
evidence of a full-file win.

## 3. Decision

Reject the extent change. The largest table with calibration saved
367,412 bytes on the 16 MB pilot. The 12% gate required 422,165 bytes.
Keep large inputs on RMG1. The lifted builds are screening tools only.
[Measurements](../../research/experiments/2026-12-14-wrap.md)
