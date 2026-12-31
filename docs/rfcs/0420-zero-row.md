# RFC 0420. Reserve the first compact row for cold reads

Flat fell just outside the Calgary time gate. Direct kept
the dense resident footprint. Can Flat avoid testing for
absent histories on every read? Use slot zero as a shared
immutable all-zero row. Size the contiguous allocation for
65,537 rows and store the actual row index in each directory
entry. Reads always use that index. Allocate on the first
update and never write row zero.

Use the same u32 directory, the same profiles and the exact
RFC 0417 procedure against a new Triple control. Test that
cold reads still return zero after all keys have been used.
All time and memory gates remain unchanged. Reject on any
stream or byte mismatch. A passing result requires a
separate scale check before a broader recommendation.

## Decision

Advance to RFC 0421. Zero reduced median peak RSS in both
directions on every panel and passed the time gates. Every file
matched the original artifact.
See the [report](../../research/experiments/2026-12-31-quartets.md).
