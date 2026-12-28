# RFC 0297. Avoid initializing cold conditional pages

The RFC 0296 warm-up showed a cost on sparse inputs. On w5,
the compact transpose used 38,188 KiB peak decoder RSS against
29,484 KiB in the parent. Allocating a vector of zeroed rows
can touch every page. A vector of zeroed scalar counters can
use the allocator's zero-fill support. This is a hypothesis
about the build and host. It is not a Rust memory guarantee.

Keep the compact keys and the same logical u32 counters. Use
a flat index 256 × row + symbol. Compare both compact builds
with the parent under RFC 0296's worker protocol. Require the
same byte and time gates, lower maximum decoder RSS across
the three development windows and no per-window peak increase
over 5%. Advance a passing flat layout to paired complete
DH01 trials with a warm-up and five repetitions on both
enwik9 endpoints and all Calgary files. Require lower peak
RSS and no pooled median regression above 3% on each panel.
If it passes, run the full enwik9 artifact with two workers.
Do not add model state, change the stream or tune on transfer.

## Decision

Accept. All repeated complete streams matched. The peak decoder
RSS fell on every development window and both transfer panels.
On full enwik9 the largest entropy worker used 195,268 KiB,
down from 207,312 KiB. The inverse sorter still determined the
overall peak. The full file restored exactly. No decoder format
or arithmetic change. See the [measurements](../../research/experiments/2026-12-28-rank-storage.md).
