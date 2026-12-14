# RFC 0180. Select a line wrap predictor on regular prose

## 1. Hypothesis and gates

RFC 0179 reduced book1 by 5,380 bytes but increased the middle
enwik9 window by 1,418 bytes. Do not apply it generally. Test a new
small-file policy where at least half the lines share a narrow range
of widths. Width can depend on the *next* word. By deferring the LF
flags we can predict each break from the number of columns the next
token would occupy. Test this against the previous letter-only
lookahead and unmodified PFX1. Require a smaller complete file on
book1, a win against max6 on **each** Calgary member and a pooled
gain on independent reflowed prose before adoption. Keep the RFC 0175
transfer panel and 1.25 per-file limit. Reject any byte mismatch.
This is a Calgary test. It cannot establish a full M2g win.

Use the first 65,536 bytes or the entire file if shorter. Count all
LF-terminated lines, measuring width in bytes excluding the LF. Require
at least 64 lines and at least half the lines in a single inclusive
window [w−9,w] for some w in 40 through 120. Keep the raster check
first and limit the trial to PFX1 inputs. No search. Reserve the
Debian CC-BY-3.0 and GFDL-1.2 files and wrap the existing MPL-2.0
text to width 64 for a controlled case. Freeze the selector before
encoding these files. Keep the earlier dispatch on all large inputs.

## 2. Experimental decoder

AUTO9 applies the policy above only when AUTO8 selects PFX1.
Use PWR1 for positive cases. Follow RFC 0163 sections 1 through 4
including the little-endian lengths, direct marker, 1 MiB block limit,
CRC of original bytes, caller output limit and rejection rules. Change
the magic to ASCII PWR1. Keep PFX1 unchanged. This is a private research
stream. It has no TAK-C identifier.

First decode the declared block length with PFX1. Reject LF (byte 10)
in this intermediate block. The encoder replaced all LF bytes by
space (byte 32). Continue the same binary arithmetic coder without
finalization or alignment. Visit spaces from left to right. Decode
one bit per space. Zero preserves space and one restores LF. Apply
the PFX1 truncation test after the last decision. Verify the original
CRC before emitting the block. Reset all state at each block boundary.

Initialize 65,536 pairs of counts, 65 rows of 16 signed weights and
all histories to zero. Positions count bytes. At each space define

- c as the number of bytes since the previous restored LF or start,
  capped at 255. Exclude the current space.
- l as the width c at the previous LF, or zero.
- n as the length of the following sequence without spaces in the
  intermediate block, capped at 128. Set t = c + 1 + n.
- f as the following intermediate byte or zero at block end.
- a as the previous restored byte and b as the two previous restored
  bytes, most recent in the low byte. Supply missing bytes as zero.
- r as the last five flag bits with the latest at the low end.

Use these 15 keys in order. All divisions below on nonnegative
integers round down.

    0, a, b, f, c, c/4, n, t, t/4, 256c+l, 256c+n,
    256t+l, r, 256a+f, (l+512-t)/2

For key k at zero-based index i take the low 16 bits of RFC 0163
H(k XOR (i times 0x9e3779b9)) using wrapping u32 multiplication.
Read all count pairs before updating any. Start the input vector with
256. Append RFC 0157 S((4096u+2048)/(u+v+1)) for each pair (u,v).
Use RFC 0163 section 4 with rows 0 and 1+c/4 only. Use the same
clamps and inverse. Change the gradient divisor to 32768, truncating
towards zero. In key order increment the observed count. If it reaches
1024 halve both counts rounding up. Preserve multiple updates on
collisions. All counts fit u16. Use i64 for the dot product. Its
magnitude is bounded by 16 times 3072 times 524288. t is at most 384.
Lookahead visits each non-space at most once in total.

## 3. Payload vector

The following hexadecimal example omits framing. The input ends with
one space. There are six flag decisions.

    original 61 0a 20 20 62 0a ff 20 61 20
    payload  61 1f 53 e4 48 b0 d5 6e a8 04 38

## 4. Additional transfer check

The license inspection included line widths. After freezing the code,
check RFC Editor text files 1952, 8878 and 9110 without inspection of
their widths. Measure verbatim files and derivatives made with the
MPL64 rule at 72 columns. Report both groups separately. Do not tune
the selector on the results. Retain the same 1.25 per-file safety gate.

## 5. Decision

Retain AUTO9 for research. The complete Calgary total fell by 5,614
bytes, with every member now smaller than the max6 reference. All three
held-out reflowed documents shrank. The unmodified documents tied.
Keep previous profiles readable. No change to stable TAK-C or CLI.
[Report and costs](../../research/experiments/2026-12-14-wrap.md)
