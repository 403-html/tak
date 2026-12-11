# Learning how much to trust a local alphabet

ATS1 learns two things separately for each front byte after block sorting. One weight chooses between the previous 16 and 256 run symbols. The second determines how much total probability to give the local alphabet. Both weights use only decoded history. MSC1 fixes the second choice at three eighths. ATC1 updates both weights immediately. ATS1 updates the memory-length weight immediately and smooths changes in alphabet reliability over 32 visits. Both new profiles use the same decoder operations and transmit zero weight parameters.

ATD1 further reduces the short-window mass when many distinct symbols occur in the previous 16 runs. The displaced probability backs off to the existing base. The decoder reconstructs the discount from the history.

ELS1 adds the exact-length expert from RFC 0145 to ATD1.

## Complete streams

| Profile | Calgary (18) | enwik9 windows (3) | Transfer (5) | Reserved (2) | Summed encode s | MB/s | Summed decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| MSC1 | 818,190 | 8,262,022 | 645,341 | 310,453 | 15.545 | 4.359 | 14.033 | 4.829 | 92,736 / 93,712 |
| ATC1 | 818,191 | 8,235,344 | 646,928 | 311,600 | 17.728 | 3.823 | 17.544 | 3.863 | 92,744 / 93,712 |
| ATS1 | 816,082 | 8,222,485 | 644,305 | 309,863 | 14.862 | 4.560 | 13.595 | 4.985 | 92,740 / 93,712 |
| ATD1 | 815,596 | 8,218,080 | 644,122 | 309,822 | 15.995 | 4.237 | 15.098 | 4.489 | 92,728 / 93,704 |
| ELS1 | 815,274 | 8,214,054 | 643,808 | 309,596 | 46.041 | 1.472 | 47.064 | 1.440 | 92,732 / 93,708 |

ATS1 beat MSC1 on all four pooled panels. Immediate updates failed on both transfer panels. The files are purposeful samples. Pooled improvements do not imply an improvement on every individual file.

## Additional transfer and repeated performance

Use ar, libsqlite3.so.0 and iso_639-3.json. Warm each profile once. Rotate the order across five measured rounds. Rates divide original MB by median total time per three files. RSS is the largest child process peak. The full enwik9 run shared the host.

| Profile | Bytes | Encode MB/s | Decode + cmp MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|
| ATS1 | 760,944 | 1.945 | 2.130 | 18,492 / 18,956 |
| ATC1 | 765,284 | 2.011 | 2.061 | 18,492 / 18,956 |
| MSC1 | 762,115 | 2.044 | 2.057 | 18,488 / 18,956 |

![Size against encoder speed, decoder speed and decoder memory](../../benchmarks/reports/2026-12-11-alphabet-trust-pareto.png)

Dotted lines connect nondominated measurements on each axis. In a separate session, ELS1 produced 760,424 bytes on these files. After one warm-up its median encode and decode-plus-compare rates over five rounds were 2.028 and 2.058 MB/s. The session used a different host load, which limits timing comparisons. [ELS1 repetitions](../../benchmarks/reports/raw/2026-12-11-exact-length-repetitions.tsv)

## Additional diversity-discount checks

| Panel | Profile | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---|---:|---:|---:|---:|---:|---:|
| RFC 0140 reserved | ATS1 | 760,944 | 1.282 | 1.950 | 1.243 | 2.010 | 18,496 / 18,952 |
| RFC 0140 reserved | ATD1 | 760,833 | 1.354 | 1.845 | 1.316 | 1.899 | 18,500 / 18,952 |
| RFC 0141 reserved | ATS1 | 436,437 | 0.792 | 1.195 | 1.198 | 0.790 | 16,688 / 16,444 |
| RFC 0141 reserved | ATD1 | 436,393 | 0.781 | 1.212 | 0.738 | 1.284 | 16,696 / 16,568 |
| RFC 0140 reserved | ELS1 | 760,424 | 4.811 | 0.519 | 2.924 | 0.854 | 18,460 / 19,064 |
| RFC 0141 reserved | ELS1 | 436,199 | 1.895 | 0.500 | 1.762 | 0.537 | 16,668 / 16,672 |

The last panel comprises strip, mime.types and DejaVuSans-Bold.ttf. [All additional discount runs](../../benchmarks/reports/raw/2026-12-11-alphabet-trust-discount-transfer.tsv)

## Full enwik9

| Profile | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| MSC1 | 183,584,938 | 317.926 | 3.145 | 242.476 | 4.124 | 711,980 / 692,928 |
| ATS1 | 182,632,197 | 301.255 | 3.319 | 375.705 | 2.662 | 711,736 / 692,824 |
| ATD1 | 182,570,705 | 394.304 | 2.536 | 233.196 | 4.288 | 711,716 / 692,776 |
| ELS1 | 182,505,693 | 367.093 | 2.724 | 273.190 | 3.660 | 711,728 / 692,772 |

ATS1 saved 952,741 bytes against fixed-trust MSC1. ATD1 saved another 61,492 bytes and ELS1 saved 65,012 more for a cumulative 1,079,245-byte reduction, with exact restoration of the complete billion-byte input. The MSC1 full run is historical. The full runs overlapped on a shared two-CPU host. Use these single-run timings as screening data.

## Calgary portfolio and checkpoints

Adding the four measured candidates to the existing selection reduced the 18 complete artifacts by 2,386 bytes to 803,918. Trying the four candidates added 9.871 summed encode seconds. The selected encodes took 4.569 s and verified decodes took 3.292 s. Peak RSS was 126,328 / 48,672 KiB. Retained profiles reuse historical timings from their original hosts. Beating PPMd on both corpora requires another 21,788 Calgary bytes and 3,676,937 enwik9 bytes. M3 requires another 52,505,694 enwik9 bytes.

## Reproduction and interpretation

ELS1 uses the last 16 exact run lengths for the current byte, discounts sparse histories and learns when to trust them. Its stripped runner measured 469,472 bytes. Use the RFC 0135 libsais revision and wrapper commands. Build the RFC 0139 model with Rust 1.85.0, edition 2024, opt-level=3 and strip=symbols. The original ATS1 runner measured 457,184 bytes and the shared library 169,744 bytes. All sizes in the tables account for the complete stream, including its type, framing, checksums and payload. The decoder executable and shared library are external for all profiles.

The host used Linux 6.18.64, AMD EPYC 9V74, Python 3.12.14, GCC 14.2.0, a two-CPU quota and an 8 GiB cgroup. Pin each operation to one CPU with a 1 GiB per-process virtual-address limit. Encode with block_runs.py encode LIBRARY MODEL SOURCE ARTIFACT PROFILE. Decode with block_runs.py decode LIBRARY MODEL ARTIFACT RESTORED INPUT_BYTES and compare with cmp. Record elapsed time with a monotonic clock and child CPU and peak RSS with wait4. Temporary files on tmpfs are separate from process RSS. All decoded outputs matched byte for byte. Additional tests cover empty, repeated and all-byte inputs, invalid framing, truncation, corruption and output limits.

The Calgary corpus contains 18 files. Take enwik9 slices of 16 MiB starting at 100, 500 and 900 million bytes. Transfer uses RFC 0136's five system files. Reserved uses /usr/bin/readelf and /usr/share/common-licenses/MPL-2.0. Offline scores compare models on the same transform, rank history and base probability. The [classical control](../../docs/rfcs/0140-alphabet-simplex-control.md) improved on the factorized model on some panels. The artifact improvement measures adaptive trust inside the existing tensor-backed codec. It does not isolate a unique advantage of tensor representations over all classical models.

[Screen](../../benchmarks/reports/raw/2026-12-11-alphabet-trust-screen.tsv) · [Repeated runs](../../benchmarks/reports/raw/2026-12-11-alphabet-trust-repetitions.tsv) · [Full enwik9](../../benchmarks/reports/raw/2026-12-11-alphabet-trust-enwik9.tsv) · [Portfolio selection](../../benchmarks/reports/raw/2026-12-11-alphabet-trust-selection.tsv)
