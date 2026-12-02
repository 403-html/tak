# RFC 0100: Test block sorting after the word transform

- Status: Rejected at the hybrid size gate
- Date: 2026-12-02
- Scope: Maximum-compression encoder research
- Format change: Experimental hybrid wrapper only

Block sorting groups bytes by their following context without
an LZ77 distance limit within the block. Test whether the TWD9
word transform still reduces size when an external block sorter
and entropy coder replace TK32. Measure libbsc 3.4.1 on its own
and after the existing 64-bank transform. Use adaptive quantized
local frequency coding with 64 MiB blocks and one thread in both
arms. Add four identification bytes and charge the complete TWD9
header and complete libbsc payload to the hybrid.

Use the RFC 0097 enwik9 windows and every Calgary file as a
separate input. Require exact restoration and under 1 GiB peak
process RSS. Compare with the existing TWD9/TK32 and Calgary
controls. Test full enwik9 if the hybrid improves the pooled
enwik9 windows by at least 0.5% over bare libbsc and saves bytes
on the selected Calgary aggregate. Report bare libbsc as an
external reference. A hybrid must demonstrate its own benefit
over that reference to advance. No libbsc source is added to TAK.

## Result

The hybrid adds 293,177 bytes across both enwik9 windows.
No Calgary hybrid file improves on bare libbsc. All streams
restore exactly. Keep libbsc as an external reference.

[Experiment report](../../research/experiments/2026-12-02-block-sorting-baseline.md)
