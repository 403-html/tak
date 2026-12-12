# RFC 0159. Longer shared suffix neighborhoods

RFC 0104 reduced fragmentation by increasing block size. Test that effect with the RFC 0157 mixture. Increase only its sort extent. A larger shared suffix neighborhood could help repeated passages. Charge the larger workspace, latency and all framing. This is a maximum-compression research setting.

LMJ2 uses LMJ1 framing with a maximum block length of 200,000,000 bytes. Use that exact length for all non-final blocks. All other fields, initialization, checksum and rejection rules remain unchanged. Preserve earlier limits for every older magic. Require the same payload as LMJ1 for all 18 independent Calgary members and the reserved binary and XML pair. Require exact full enwik9 recovery under a 1 GiB process limit and a smaller artifact than LMJ1. Reject if either operation exceeds the limit. The five bytes of sorting workspace and data per source byte leave about 70 MiB for process overhead. Release earlier buffers before sorting the next block.

Use LMP2 as a matched control with the same block size and the LMP1 projection. Freeze this comparison before observing either full-file result. Attribute only the difference between LMJ2 and LMP2 to retention of the joint posterior at this extent.

## Decision

The wider blocks reduced full enwik9 size within the process limit. Retain for research. [Measurements and limitations](../../research/experiments/2026-12-12-run-mixture.md)
