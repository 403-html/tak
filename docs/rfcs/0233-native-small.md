# RFC 0233. One process for small files

FAST12 beat ZPAQ method 5 on each Calgary member in complete
size and decode time. It missed encode time on trans. Interpreter
startup, an unused sort workspace and two temporary files may
matter for small inputs. Test a native Rust implementation of
the existing FAST12 framing and routing up to 1 MiB. Keep every
decision, cost of selection, checksum and compressed byte. Do
not pass a preselected method. No new format or external state.

Screen trans, obj2, book2 and paper3 first. If needed, separately
test padding the 27 mixer inputs to a full vector boundary with
zeroes. Require identical hashes. Compare one warm-up and five
rotated rounds against FAST12 and method 5. Require a smaller
artifact, lower median time and lower peak RSS in both directions
on each of the 18 Calgary members. Treat this as a development
test. Check transfer on standard Canterbury and two previously
unused local files after freezing. Require exact cmp, byte identity
with FAST12 and a 1,000,000,000-byte address limit. Reject invalid
frames before creating output. Keep the public CLI unchanged.

## Interface and limits

The research executable accepts small-pack INPUT OUTPUT and
small-unpack INPUT OUTPUT LIMIT. Use the same FC12, FW12 and
RBC1 payloads as FAST12. Read at most 1 MiB plus one byte for
encoding. Reject the extra byte. Apply the same raster test to
at most 512 KiB. Stop at any qualifying lag. If none qualifies,
use the existing regular line test on the first 64 KiB.

All integers are unsigned little-endian. Offsets 0 and 4 hold
four magic bytes and the eight-byte original size. Reject unknown
methods, size above 1 MiB or output above the caller's limit.
Empty input ends at offset 12. Otherwise offsets 12, 16, 20
and 24 hold four-byte original length, direct marker 1, coded
length and CRC-32 of the original bytes as in block_runs.py.
Require original length equal to the size stored in the header and coded length
from 1 through twice that size plus 8. Payload starts at offset
28 and consumes all remaining bytes. Reject trailing or missing
bytes, decoder errors, length mismatch and checksum failure.
Read at most 2 MiB plus 37 bytes including the overrun probe.
Create a new file only after validation. The CRC detects accidental
corruption. Existing research readers remain compatible.

## Decision

Retain the native path. All five comparisons passed on Calgary.
FAST12 also passed on this host. The fixed-byte improvement was
lower total elapsed time. Reject FAST12 as the only policy because
of the Canterbury spreadsheet loss. See [measurements](../../research/experiments/2026-12-17-native.md)
and [RFC 0234](0234-native-stride.md).
