# Two memory lengths for predicting the next run symbol

MSC1 tracks the last 16 and 256 run symbols. At each visit to the same front byte its rank-two posterior changes the relative weight given to those histories. MSS1 has identical emissions, integer arithmetic, initial weights, history and base model. It smooths the updated weight over 32 visits. ALC1 is the previous 64-run record holder. Neither new profile increases tensor rank.

## Complete artifact screen

One complete stream per input. The windows are three separate 16 MiB slices. Panel totals include all framing. A lower total wins.

| Profile | Calgary (18) | enwik9 windows (3) | Transfer (4) | Reserved (3) | Structured (3) |
|---|---:|---:|---:|---:|---:|
| ALC1 | 821,702 | 8,295,778 | 342,281 | 235,313 | 2,092,557 |
| MSS1 | 818,921 | 8,271,271 | 341,218 | 234,267 | 2,103,036 |
| MSC1 | 818,190 | 8,262,022 | 340,604 | 234,192 | 2,098,451 |

| Profile | Summed encode s | MB/s | Summed decode + compare s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|
| ALC1 | 20.053 | 3.337 | 18.769 | 3.565 | 92,724 / 93,748 |
| MSS1 | 22.562 | 2.966 | 19.729 | 3.391 | 92,724 / 93,748 |
| MSC1 | 21.724 | 3.080 | 19.480 | 3.435 | 92,732 / 93,744 |

MSC1 passed all four preregistered panels. The extra structured panel exposed a limit. MSC1 saved 395 bytes against ALC1 on JSON but grew by 3,844 bytes on SQLite and 2,445 bytes on the collaboration graph. It still beat the matched smoothed update on each of those files. A next experiment could test whether an encoder can select the better profile from a bounded sample on unseen structured files. Charge sample encoding to selection time and compare the selected complete size with the smaller of the two full encodings.

## Full enwik9

| Profile | Bytes | Encode s | MB/s | Decode + compare s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| ALC1 | 184,331,563 | 405.172 | 2.468 | 316.032 | 3.164 | 712,164 / 693,052 |
| MSS1 | 183,731,619 | 300.624 | 3.326 | 241.639 | 4.138 | 712,012 / 692,940 |
| MSC1 | 183,584,938 | 317.926 | 3.145 | 242.476 | 4.124 | 711,980 / 692,928 |

Full-file timings are single-run screening measurements. The full-file saving for MSC1 against ALC1 was 746,625 bytes. Holding both alphabet windows and the tensor-backed base fixed, the posterior update saved 146,681 bytes against smoothing. Testing both new encoders took 618.550 summed wall seconds. The ALC1 full-file timing is historical and was measured on a different CPU. Use the same-host panel measurements to compare speed.

## Calgary selection

The 18 selected files total 806,304 bytes, saving 3,005 against the previous selection. Trying both new encoders cost 3.513 additional summed seconds. The selected encodes took 3.133 s and the decodes 1.851 s. Peak RSS was 126,328 / 48,672 KiB. Selection preserves historical timings for older retained streams and mixes hosts. A strict PPMd win requires another 24,174 Calgary bytes and 4,756,182 enwik9 bytes. M3 requires another 53,584,939 enwik9 bytes.

## Repeated performance on the reserved panel

After the full-file runs, warm each profile once, then rotate the three profiles through five measured rounds. Rates divide original MB by median summed seconds per round. RSS is the largest measured process peak. Small files include startup overhead.

| Profile | Bytes | Encode MB/s | Decode + compare MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|
| ALC1 | 235,313 | 1.145 | 1.133 | 16,180 / 15,928 |
| MSC1 | 234,192 | 0.814 | 1.052 | 16,180 / 16,048 |
| MSS1 | 234,267 | 1.067 | 1.092 | 16,180 / 16,052 |

![Nondominated size, speed and decoder memory measurements on the reserved files](../../benchmarks/reports/2026-12-10-alphabet-timescale-streams-pareto.png)

Dotted lines connect nondominated points in each panel.

## Reproduction and limits

Use the RFC 0135 implementation at e907d432 with Rust 1.85.0, GCC 14.2.0, Python 3.12 and libsais 9dfb327003f4fd62a649ff31e5538e7f7b734cba. The screen and new full runs used Linux 6.18.64, AMD EPYC 9V74, a two-CPU quota and an 8 GiB cgroup. Each process had a 1 GiB virtual-address limit and used one pinned logical CPU. Concurrent profiles shared the host for single-run screens and full files. Temporary files on tmpfs are separate from reported process RSS. All sizes include model identifiers, framing, checksums and payload. The windows and weights derive entirely from decoded history.

Use all 18 Calgary members, the original enwik9 input and RFC 0134's window offsets. Transfer comprises /usr/bin/ls, /usr/share/zoneinfo/zone1970.tab, DejaVuSansMono.ttf and RFC 0133's deterministic noise file. Reserved comprises /usr/bin/od, /usr/share/common-licenses/GFDL-1.2 and DejaVuSerif-Bold.ttf. Fonts reside in /usr/share/fonts/truetype/dejavu. Structured repeats the RFC 0131 PROJ database, ISO JSON and ca-CondMat graph. Held-out files are a small purposeful sample. Corpus hashes and per-operation wall time, CPU time and RSS are in the raw rows.

Build libsais from its source directory with `gcc -O3 -shared -fPIC -Iinclude src/libsais.c -o libsais.so`. The combined stripped Rust runner measured 457,184 bytes and the shared library 169,744 bytes. Both use the same Python wrapper. Execute the following commands with the input size substituted for BYTES. Record wall time and maximum child RSS around encode and around decode plus cmp. Check SHA-256 for input and complete stream.

```sh
rustc --edition 2024 -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o model
ulimit -v 1048576
taskset -c 0 python3 benchmarks/runners/block_runs.py encode ./libsais.so ./model INPUT ARTIFACT MSC1
taskset -c 0 python3 benchmarks/runners/block_runs.py decode ./libsais.so ./model ARTIFACT RESTORED BYTES
cmp INPUT RESTORED
```

Integrity checks also exercised empty, single-symbol, repeating and all-byte inputs. Both profiles restored all eight cases and rejected 36 malformed or over-limit attempts. The independent RFC 0135 frequency trace covers both updates. No stable stream ID or CLI default changes here.

[Per-file measurements](../../benchmarks/reports/raw/2026-12-10-alphabet-timescale-streams-screen.tsv) · [Full enwik9](../../benchmarks/reports/raw/2026-12-10-alphabet-timescale-streams-enwik9.tsv) · [Calgary selection](../../benchmarks/reports/raw/2026-12-10-alphabet-timescale-streams-selection.tsv) · [Repeated runs](../../benchmarks/reports/raw/2026-12-10-alphabet-timescale-streams-repetitions.tsv)
