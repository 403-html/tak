# RFC 0132. Evaluate a bounded reciprocal table for local frequencies

RFC 0131 needs two divisions when a rank bit has nonzero local mass. The first denominator is 65536n with n between 1 and 64. Test whether a 65-entry constant table reduces codec time while preserving every frequency. This is a local implementation experiment and changes no stream.

Let x=floor((m+32768n)/65536). The required rounded frequency before clamping is floor(x/n). Replace it with floor(x ceil(2^32/n)/2^32). Here x≤262144 and n≤64, so x/2^32<1/n. The ceiling adds less than that to x/n. A nonintegral x/n is at least 1/n below the next integer and an integral quotient is unchanged. Compute the product in u64.

Compare unchanged and table builds using identical compiler options, core and sorted input. Use a 1 MiB enwik9 slice at offset 100000000 and the PROJ database's first 1 MiB. Verify byte-identical payloads and exact sorted data after decoding. Warm up once, rotate build order for five repetitions and record wall, CPU time and RSS separately. Accept only if median encode and decode CPU time each improve on both inputs. Treat single-host observations as component measurements. Do not equate them to complete archive throughput.

## Decision

Adopt the reciprocal table. Both builds produced identical payloads on each input, and all decodes restored the sorted bytes. Median user plus system CPU seconds over five measured repetitions follow.

| Sorted input | Operation | Division s | Table s | CPU time saved |
|---|---|---:|---:|---:|
| enwik9 | encode | 0.451029 | 0.441464 | 2.12% |
| enwik9 | decode | 0.409827 | 0.403620 | 1.51% |
| proj.db | encode | 0.293479 | 0.286050 | 2.53% |
| proj.db | decode | 0.281017 | 0.274336 | 2.38% |

Use the RFC 0131 host and compile flags. Build the division version from 57dd559 and the table version with this change. Pin to CPU 2. Run the existing libsais BWT once on each slice. Invoke the Rust runner with encode SORTED PAYLOAD ALC1 and decode PAYLOAD RESTORED 1048576 ALC1. Each round tests both builds, reversing order on odd rounds. Compare restored bytes and payload digests. The main README uses the complete-file timings from the division build. The component speedup has not been measured on full enwik9. [All 48 observations with hashes, wall time and peak RSS](../../benchmarks/reports/raw/2026-12-05-local-frequency-division.tsv)
