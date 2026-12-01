# One-byte dictionary word codes

[RFC 0082](../../docs/rfcs/0082-twd3-one-byte-word-codes.md)
uses the same dictionary as RFC 0079 and a shorter representation
of its first 12 words. It escapes occurrences of the reserved bytes.

| Input | TWD2 bytes | TWD3 bytes | TWD3 minus TWD2 |
|---|---:|---:|---:|
| enwik9-124999680 | 2,312,623 | 2,308,877 | −3,746 |
| enwik9-624951296 | 2,167,750 | 2,163,505 | −4,245 |
| Silesia dickens | 2,720,777 | 2,715,556 | −5,221 |
| Silesia reymont | 1,335,918 | 1,336,673 | +755 |

All eight decodes restore exactly. The control artifact hashes match
RFC 0081's occurrence-count arm. The one-byte codes save 7,991
bytes (0.178%) on the pooled enwik9 windows. This misses the
0.25% requirement. Retain the previous full enwik9 reference
of 232,193,874 bytes, 16,519,678 bytes above xz -9.

## Reproduction

Use the same inputs, complete-artifact procedure and pinned host
as [RFC 0081](2026-12-01-twd2-word-coverage.md). In the candidate
arm, add `--short-codes` when running `word_dictionary.py prepare`.
Use the same wide-chain inner encoder, concatenate header and
payload, and verify via the direct decoder and `cmp`. Time the
four stages and record process RSS with `measure.py --cpu-time`.
Source `9cd8d7f` plus RFC 0082. One screening run per arm.

- [Raw trials](../../benchmarks/reports/raw/2026-12-01-twd3-one-byte-word-codes.tsv)
