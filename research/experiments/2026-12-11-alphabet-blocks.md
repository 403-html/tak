# Cost of switching profiles at independent 1 MiB boundaries

Each row sums complete inner streams. The best split total takes the smaller of ALC1 and MSC1 on each block. This gives the maximum possible saving for this partition before any outer-container overhead.

| File | Blocks | Best unsplit bytes | Split ALC1 bytes | Split MSC1 bytes | Best split bytes | Local switching saves¹ | Net extra bytes vs unsplit |
|---|---:|---:|---:|---:|---:|---:|---:|
| proj.db | 9 | 1,310,246 | 1,314,760 | 1,317,764 | 1,312,921 | 1,839 | 2,675 |
| ca-CondMat.txt | 3 | 740,330 | 737,477 | 738,868 | 737,477 | 0 | -2,853 |
| magic.mgc | 10 | 260,321 | 295,698 | 293,552 | 293,552 | 0 | 33,231 |
| freedesktop.org.xml | 3 | 196,757 | 215,237 | 214,402 | 214,402 | 0 | 17,645 |

¹ Difference from the smaller fixed profile under the same partition. Both columns charge the same inner-stream headers.

The best split total shrank by 178 bytes on the structured panel and grew by 50,876 bytes on transfer relative to choosing the better whole-file stream for each file. The prespecified gate failed. The enwik9 windows were therefore unnecessary for this partition.

Encoding both candidates took 12.745 summed wall seconds. The selected encodes took 6.362 seconds (3.870 MB/s). Decode plus byte comparison took 5.844 seconds (4.213 MB/s). Selected peak encoder and decoder RSS were 16,820 and 16,688 KiB. These are single-run screening measurements.

Use the [RFC 0136 environment and unsplit controls](2026-12-11-bounded-alphabet.md). Split each eligible input at multiples of 1,048,576 bytes with a final short block when needed. Run both RFC 0135 encode, decode and cmp commands on every block in offset order. Every block under both profiles matched the corresponding source bytes. The raw rows identify each original file, byte offset, input digest, artifact digest and process costs.

[All block measurements](../../benchmarks/reports/raw/2026-12-11-alphabet-blocks.tsv)
