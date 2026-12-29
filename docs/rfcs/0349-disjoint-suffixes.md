# RFC 0349. Count a past successor once

The last eight successors for nested suffixes can include the
same run in three banks. This may exaggerate weak evidence when
the adaptive weights are still cold. Use RFC 0344 joint. Stamp
each observation with its zero-based run index within the piece.
A piece is smaller than 2^32 bytes, so each stamp fits u32.
Give a run to the deepest matching bank that still holds it.
Check only live entries. Preserve the order of the surviving
observations and their singleton flags.

Compare exclusion at rank splits, at singleton decisions, and
at both. Allocate the same stamps in each build. This adds
6,291,456 bytes of table data. Do not transmit them. Require
an improvement over joint and the RFC 0335 gates. Reset all
state at each piece. No changes to public decoding.

## Decision

Reject. Removing overlap added 151 bytes at rank splits, 17 at
singleton decisions and 167 at both. See the
[report](../../research/experiments/2026-12-29-run-context.md).
