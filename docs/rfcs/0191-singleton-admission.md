# RFC 0191. Delay allocation until a context branches

## Hypothesis

A context that has only produced one byte needs one count and the
byte. Its two binary trees are redundant. Avoid inserting such
contexts into the full table until the first different byte.
Concentrate the larger table on branching histories. This can save
lookups on sparse contexts. It may also discard useful evidence
if unrelated keys replace each other in the admission table.

## Controls and gates

Use the RFC 0189 replay as the primary control. Instrument the
4 MB nested prefix for replacement and occupancy. Compare direct
admission with the same mechanism disabled at the smaller tree cap.
Count full files. Require exact restoration, at most 1 GiB per
process and at least 1% savings over wide on the 16 MB nested
prefix before a 64 MB test. Retain the 12% long gate, with no
individual transfer growth over 25%. Check on independent text
and binary before a full run. Test fewer slots and a second-chance
policy only if cache misses are material. No TAK-C change.

## Probe definitions

Tiny is wide with 2^24 trees. Memo and assoc add 2^26 four-byte
entries. For key k with zero-based expert i, hash
263k XOR ((i+1) times 0x9e3779b9) with RFC 0163 H. Use the low 26
bits of this hash as the slot and the low 16 bits of H applied
again, OR 1, as the tag. Start empty. The other fields are one
byte and a count. A nonempty tag with zero count means use the
ordinary trees. Read all entries before coding the byte. Update
in key order. A miss supplies zero features. After observing the
byte, store it with count one. A singleton supplies pure counts
for its observed byte only while the known prefix matches. Increase
its count up to 255 on a hit. For a different byte, switch the
entry to ordinary trees. Seed the paths of both bytes in that order.
Use the normal hash and replacement rule for these trees.

Memo uses a single slot. Seed only empty nodes with the old count
or with one for the new path. This approximation neglects the new
observation at shared nodes. Assoc uses four slots in the order
i, i XOR 1, i XOR 2, i XOR 3. Take a matching or empty slot,
otherwise the first lowest count, treating branching entries as 256.
On promotion set the old path to its pure count and apply the normal
update on the new path including the shared nodes. This changes two
variables. Attribute no size difference to associativity alone.
Only experimental, isolated streams are measured.

## Decision

Reject. Assoc removed most premature replacements. At 16 MB it saved
18,826 bytes over wide, below the required 30,650. This does not
isolate the effect of admission from the new seeding rule. See
[results](../../research/experiments/2026-12-14-nested.md).
