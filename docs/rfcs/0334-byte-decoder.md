# RFC 0334. Fit the Dg58 decoder rows in bytes

RFC 0333 saved 130725 bytes but missed the decode budget. Its
two-by-two comparison kept u32 counts for comparability with
unbounded histories. In the short arm every conditional cell
is at most its row total, which is at most 128. Use u8 for this
arm alone. This removes 13369344 bytes of counter storage.
Keep all sums in u32. Test the default native release build and
a single code generation unit with fat link-time optimization.
Use the same original inverse sorter throughout.

Require identical complete archives and exact restoration on all
23 small files. Compare pooled decode time against the original
Dg58 build. Take the faster byte build to one full decode of
the frozen RFC 0333 archive if its small decode is within 5% of
the original and peak memory falls. No encoder reselection.
Require the same 1 GB limit, intermediate and restored digests,
byte comparison and 25% full time gate against RFC 0321. Keep
both the failed and replacement timings. Do not infer causation
from a single full decode.

## Decision

Keep Dg58 with the fused byte decoder as a size-first research
option. It decoded all 161189451 bytes of the archive in 728.68
seconds and restored all one billion input bytes exactly. The
classical model produced the size gain in RFC 0333.
See the [report](../../research/experiments/2026-12-29-history.md).
