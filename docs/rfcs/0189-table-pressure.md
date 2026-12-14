# RFC 0189. Spend bounded memory on sparse field history

RFC 0187 added four phrase keys. It improved both independent files
but lost 5,214 bytes to stack at 16 MB. More keys compete for the
same slots. To isolate eviction pressure, compare stack and g with
their original 2^24 slots and with 3 × 2^23 slots. Keep every other
parameter fixed. Map hash x into the larger table using the high
32 bits of x times the slot count. Include a 2^24 high-product
control for stack to distinguish changing hash bits from capacity.

The larger trees occupy 629,145,600 bytes. Limit the probe to 64 MB
input. A 64 MB copy, 64 MB source, 128 MB coded capacity, maps and
tables leave headroom below 1 GiB. Keep the process cap and measure
actual RSS. No change to public bounds. Compare complete 16 MB files
directly. Require at most 3,095,870 bytes, an improvement over both
same-capacity g and smaller stack controls, and exact restoration.
Check the frozen winner against the two previous transfer files
and use RFC 0188 for the next gate. These files are now regression
checks. Do not select or tune by their results.

## 2. Decision

Changing hash bits saved 57 bytes for stack. Growing the table then
saved 12,733. At equal capacity, wide beat wideg by 55,832 bytes.
It passed the pilot with 11,554 bytes to spare and improved both
transfer files against g. Use wide for RFC 0188. See the
[report](../../research/experiments/2026-12-14-fields.md) and
[isolated replay](../../research/experiments/2026-12-14-fields.patch).
