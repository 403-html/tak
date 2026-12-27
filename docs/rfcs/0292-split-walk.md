# RFC 0292. Interleave inverse walks without stored anchors

Each inverse lookup depends on the preceding result. A single
thread can issue more independent memory requests by starting
at several rows. Cut the LF path at row numbers divisible by
65,536, excluding the primary row. Include row zero. Every
valid path visits all rows exactly once. Walk 16 fragments at
a time and record their ends. Join them from zero to primary.
No encoder change, new metadata or external model.

Bound total emitted bytes by N. A valid join visits each cut
once, consumes N bytes and ends at primary. Reject early ends,
repeated or missing cuts, disconnected cycles and excess output.
Use at most N extra temporary bytes. Include temporary I/O
in timing. Fall back to the serial implementation if index and
bookkeeping cannot fit. Never weaken the original index guard.

Compare with the parent of RFC 0291 on its prefix and Calgary
screen. Require exact restoration, at least 15% lower median
prefix time and a full DH01 inverse win above 15% under the same
process limit. Require full-file cmp after expansion. Keep the
small default path unchanged. Do not mix in RFC 0291 changes.

## Decoder procedure

Use the existing global index and rank rule. Row zero starts
the reverse traversal. Primary is the terminal row. For any
other row r, look up r minus one if r exceeds primary, else r.
The symbol c and its zero-based rank give the next row as
one plus the number of smaller symbols plus the rank. Every
nonterminal row has one successor. Every nonzero row has
one predecessor, since each rank occurs once for its symbol.
Thus an invalid transform can have separate cycles. Reaching
primary alone does not establish that the transform is valid.

Start one fragment at each cut in ascending order, with up to
16 active. Advance each active lookup one tree level before
processing the leaves. On a leaf, append c to its fragment
and subtract one from a shared remaining count. Reject underflow.
If the successor is primary or another cut, record the successor
and reuse the lane for the next unstarted fragment. Otherwise
continue from the successor. Retire a lane when no work remains.
Use one thread.

Reverse and spill each 32 KiB chunk or fragment tail. Record
offset and length. Require zero remaining when all lanes finish.
Starting at cut zero, consume each fragment link at most once.
Copy chunks in traversal order into successively lower output
ranges, starting at the end of the output. Reject missing links,
repeated links and underflow. Require primary and exactly N
bytes in the join. Every fragment emits at least one byte.
A cycle without cuts fails the traversal length check. A cycle
with cuts fails the join. Retain all frame and checksum checks.

## Resource and compatibility impact

For N at most one billion, allocate at most 15,259 fragment
records and 16 chunk buffers. The number of chunk descriptors
is at most floor(N / 32768) plus the number of cuts.
Reserve 8,000,000 bytes from the existing 959,000,000-byte
index budget for split bookkeeping. If the selected index
exceeds the reduced budget use the existing serial walk.
The extra scratch file uses at most N bytes. Create it
exclusively. Propagate I/O errors. Keep the stream unchanged.

## Decision

Accept as an opt-in research decoder. The prefix improved by
44.47%. The full inverse improved by 51.69% in one pair and
restored the exact original bytes. Peak process RSS rose by
2,420 KiB. Forcing this path increased total Calgary inverse
time by 14%. Keep the default and small-input paths unchanged.
See the [report](../../research/experiments/2026-12-27-inverse.md).
