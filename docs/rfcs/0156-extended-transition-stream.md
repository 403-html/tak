# RFC 0156. Extend the conditional history without increasing tensor rank

Use RFC 0154 with a 4096-transition FIFO. XGC1 updates immediately and XGS1 uses the smoothed gate. Both retain the 16-run and 256-run ordinary alphabets, pooled table, length model and framing. For the conditional expert enumerate the full move-to-front order until every transition for the front has been counted. Ranks absent from the last 256 runs can still carry conditional probability. Keep unsigned 16-bit counts and 64-bit products. The largest conditional prefix sum is at most 4096 and 4096 squared times Q squared fits u64. The FIFO adds 7680 bytes of state relative to SGC1.

Require XGC1 to beat both SGC1 and XGS1 on RFC 0155's seven pooled panels with exact restoration below the 1 GiB process limit. Freeze a prospective test using /usr/bin/ld.bfd and /usr/share/gdal/gdalmdiminfo_output.schema.json where installed. Use /usr/share/gdal/gdalvrt.xsd if the schema is missing, marking that sample as reused. Require a smaller combined total than SGC1 on this panel before full enwik9. Measure both new profiles at full scale if passed.

Independent enumeration of the RFC 0135 rank paths gives hexadecimal 49b74b8fbac1bc03 for XGC1 and 52e11e1e77451c55 for XGS1.

## Decision

XGC1 passed the pooled screens and restored full enwik9 from 181,121,937 bytes. [Measurements and controls](../../research/experiments/2026-12-12-joint-stream.md)
