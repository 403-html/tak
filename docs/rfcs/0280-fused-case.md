# RFC 0280. Fuse space and case before block sorting

RFC 0168 duplicated the first byte of every capitalized word.
If an uppercase ASCII letter follows a space, replace the space
with a marker and lowercase the letter. This keeps the original
length for that pair while grouping suffixes with both cases.
Compare with the earlier explicit marker and unchanged RMG1.
Also test a second marker for capitals without a space. Escape
literal marker bytes. No word list, language hint or file label.

Use the existing independently sorted two-million-byte enwik9
windows at offsets 100, 500 and 900 million. Count complete
files including a private method, original length and CRC.
Require 0.1% pooled savings over RMG1 and exact inversion.
Advance the smallest qualifying trial to both existing enwik9
endpoints and all Calgary files. Require savings on both
endpoint files and pooled Calgary with no file exceeding
1.25 times the control. Keep the decimal GB process limit.
Do not promote slice wins to a complete enwik9 result.

## Decision

Reject. Explicit added 230 bytes. Space added 3,049. Dual added
992. Neither kind of marker cleared the gate.
See the [report](../../research/experiments/2026-12-21-collation.md).
