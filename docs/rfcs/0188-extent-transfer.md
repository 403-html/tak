# RFC 0188. Require the gain to survive a larger sort

The direct table stops growing at two million bytes. A larger sort
can continue to improve its neighborhoods. Test whether any advantage
after RFCs 0182–0187 survives four times the input on a separate
region. Freeze the smallest complete qualifying 16 MB pilot. Require
the two transfer checks in RFC 0186. Stop if none qualify.

Compare one 64,000,000 byte block at decimal offset 300,000,000
against one RMG1 block over the same bytes. This region is outside
this series of development slices. Charge all framing. Require a
12% reduction, 1 GiB per process, no side information and exact
byte comparison. Reject this route to M2g on failure. Do not select
per region. Full enwik9 and Calgary remain the only checkpoint tests.

## Decision

No candidate from RFCs 0182–0187 passed the first gate. RFC 0189
qualified wide. It saved 1,448,832 bytes at 64 MB but missed the
required saving by 111,599 bytes. Reject promotion. The comparison
also changes the region, so it cannot isolate the effect of extent.
[Results](../../research/experiments/2026-12-14-fields.md)
