# RFC 0168. Sort direction and case boundaries

## Problem and hypothesis

A suffix neighborhood can group word endings and separate words with
a common beginning. Reversing the input exchanges these roles. Moving
capitalization to a marker before each lowercase letter can let sorted
suffixes share both cases. Both are reversible without a dictionary.

## Protocol

Test reversal, case markers and their combination on the same three
windows and linker/schema pair as RFC 0166. Escape marker 1 as 1,1
and encode ASCII capitals as 1 followed by the lowercase letter.
Apply case mapping before reversal. Use LMJ3 internally for the screen
and charge a four-byte trial identifier and an eight-byte original
length. Time transformation, inversion and comparison. Require 0.1%
pooled savings on the windows, no transfer size above 1.25 times
control, and exact recovery. Stop before a public format if these fail.

## Decision

Reject all three. Case mapping alone saved 852 bytes on the windows
but added 2,886 bytes on the linker and schema pair. Reversal made
the windows larger with or without the marker. The private screening
wrapper consisted of R, C or CR padded to four bytes with zeros,
the original length as little-endian u64 and the complete LMJ3 file.
The screening script used whole-file buffers on small trusted inputs.
It is unsuitable for untrusted streams or full enwik9.
[Measurements](../../research/experiments/2026-12-13-rank-boundaries.md)
