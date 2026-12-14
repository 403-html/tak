# RFC 0193. Remove repeated divisions from the retained model

The direct route is slower than RMG1. Test whether the retained
decoder can avoid repeated count arithmetic without any change in
prediction. Every count pair consists of two bytes. Precompute
the original integer log odds for every pair. Compare with also
tabulating both next states and with the original implementation.
Preserve sequential updates when indices collide.

Use the three 2 MB sorted slices from RFC 0174. Require identical
payload hashes and exact decoded bytes on every arm. Require 5%
lower pooled decoder CPU time and no encoder regression above 5%
before a repeated complete-stream comparison. For that comparison
alternate order, use a warm-up and five repetitions on the 4 MB
nested prefix and a separate binary and text panel. Require a
median decoder wall improvement and exact complete streams on
both panels. Keep one worker and 1 GiB per process. Reject if
additional table initialization costs erase the gain. No method
or wire change.

## Setup and decision

For lut, initialize 65,536 signed 16-bit values once per model.
At index a + 256b use the log table entry at floor((4096a+1024) /
(a+b+1)). For next, also initialize both next count pairs by
applying the original update to a copy for each bit. Each access
reads the current pair before indexing. Leave all other code
unchanged. The extra space is 128 KiB for lut or 384 KiB for next.
Both arms reduced isolated CPU cost. Advance lut, the faster isolated
decoder, to the complete trial. All hashes matched, but median
decode wall time grew on the nested prefix. Reject both changes.
[Measurements](../../research/experiments/2026-12-14-nested.md)
