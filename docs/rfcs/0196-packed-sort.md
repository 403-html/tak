# RFC 0196. Build the global transform below one decimal GB

## 1. Hypothesis and limits

A one-billion-byte source buffer alone exhausts the process budget.
The prior sort peaked at 1,026,844 KiB. Compress groups of eight
low bytes into seven in encoder memory. Escape other groups by
index into a bounded array. Preserve all original bytes during
comparison. This is temporary encoder storage only.

Run under a 1,000,000,000-byte address-space limit. Compare with
the RFC 0170 transform on nested 4 and 16 MB prefixes and on the
verified full enwik9 transform from RFC 0174. Require the exact
same primary index and every sorted byte. Test boundary lengths,
high bytes, resource rejection and an independent file. Reject
any mismatch. Keep original stream syntax and method identifiers.
If packing cannot fit, report a resource error before growing
past the allocation limit. Compare sorting speed as well as size
and memory. Do not claim a new compressed size.

## 2. Decision

Reject the original three-byte split. On enwik9 a bucket exceeded
six million positions. Rejecting that input preserved the cap.
RFC 0197 retains the input representation. The ordinary sorter is
faster on small inputs. See the [measurements](../../research/experiments/2026-12-14-lean.md).
