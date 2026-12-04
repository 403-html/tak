# Tensor switching after context-order modeling

Four experiments keep the TKA5 predictor and complete block format. Each tests a different source of evidence for the next rank or length bit. The first three missed their acceptance gates. The fourth estimates how frequently recent low-probability events actually occurred.

| RFC | New evidence | Tensor chain | Control |
|---|---|---|---|
| 0116 | Third distinct move-to-front byte | TTH6 | TTF6, equal weights |
| 0117 | Residuals at nearby visits to the same decision and byte pair | TRH7 | TRS7, scalar residual |
| 0118 | Previous run magnitudes jointly with two byte identities | TGH8 | TGF8, equal weights |
| 0119 | Calibration error by confidence, front byte and two recent rare outcomes | TCH9 | TCF9, equal weights, TCS9, smoothed weights and TCD9, direct calibration |

## Screening

Cells show complete artifact bytes. Each Calgary and Canterbury member has its own stream. Each enwik9 window has its own stream. Debian contains the same three files as RFC 0115 and provides a transfer check after their initial use there.

| Profile | Calgary | enwik9 windows | Silesia | x-ray and xml | Canterbury | Debian |
|---|---:|---:|---:|---:|---:|---:|
| TKA5 | 836,550 | 6,802,173 | 20,224,879 | 4,278,427 | 482,228 | 280,625 |
| TTH6 | 836,055 | 6,805,785 | 20,234,974 | 4,288,601 | 481,749 | 279,050 |
| TTF6 | 837,226 | 6,866,071 | 21,590,443 | 4,590,181 | 491,111 | 279,673 |
| TRH7 | 861,553 | 7,049,334 | 20,583,709 | 4,319,916 | 498,203 | 284,017 |
| TRS7 | 838,633 | 6,823,545 | 20,251,245 | 4,285,945 | 483,616 | 278,812 |
| TGH8 | 837,120 | 6,809,264 | 20,256,048 | 4,288,733 | 482,118 | 280,283 |
| TGF8 | 841,770 | 6,877,689 | 21,152,467 | 4,411,002 | 498,551 | 282,103 |
| TCH9 | 834,273 | 6,789,182 | 20,177,378 | 4,271,568 | 478,796 | 279,829 |
| TCF9 | 834,937 | 6,792,710 | 20,189,877 | 4,273,193 | 480,076 | 280,098 |
| TCS9 | 834,669 | 6,791,392 | 20,185,187 | 4,272,090 | 479,334 | 279,999 |
| TCD9 | 836,426 | 6,793,360 | 20,187,814 | 4,273,798 | 480,281 | 280,685 |

| Profile | Summed encode s | Summed decode and compare s | Encode peak KiB | Decode peak KiB |
|---|---:|---:|---:|---:|
| TKA5 | 122.561 | 117.637 | 260,700 | 262,240 |
| TTH6 | 93.700 | 87.234 | 260,692 | 262,244 |
| TTF6 | 104.460 | 115.452 | 260,692 | 262,352 |
| TRH7 | 87.128 | 116.107 | 260,696 | 262,244 |
| TRS7 | 186.211 | 206.314 | 260,712 | 262,244 |
| TGH8 | 149.521 | 177.980 | 260,708 | 262,256 |
| TGF8 | 231.458 | 311.713 | 260,708 | 262,256 |
| TCH9 | 227.594 | 204.772 | 260,716 | 262,260 |
| TCF9 | 378.706 | 245.208 | 260,716 | 262,264 |
| TCS9 | 298.038 | 272.764 | 260,732 | 262,268 |
| TCD9 | 263.812 | 218.884 | 260,724 | 262,268 |

[Per-file sizes, timings, peak memory, digests and restoration checks](../../benchmarks/reports/raw/2026-12-03-calibration-transfer-screen.tsv)

## Full enwik9

| Profile | Bytes | Encode s | MB/s | Peak KiB | Decode and compare s | MB/s | Peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| TKA5 | 188,807,134 | 306.736 | 3.260 | 713,096 | 202.396 | 4.941 | 693,656 |
| TCF9 | 188,543,335 | 787.344 | 1.270 | 713,052 | 511.562 | 1.955 | 693,632 |
| TCS9 | 188,505,796 | 1021.967 | 0.979 | 713,172 | 565.453 | 1.768 | 693,624 |
| TCH9 | 188,450,414 | 790.282 | 1.265 | 713,156 | 506.193 | 1.976 | 693,620 |
| TCD9 | 188,521,520 | 628.790 | 1.590 | 713,176 | 526.865 | 1.898 | 693,624 |

The tensor chain saved 356,720 bytes against TKA5. With identical calibrated emissions the chain used 92,921 fewer bytes than fixed weights. Between the chain and the smoothed control, TCH9 won by 55,382 bytes. Direct calibration used 71,106 more bytes than the chain. TKA5 already includes earlier tensor predictors. The change against TKA5 includes calibration and its interaction with the mixture rule.

[Full measurements](../../benchmarks/reports/raw/2026-12-03-calibration-transfer-enwik9.tsv)

Trying all four RFC 0119 candidates on enwik9 cost 3228.382 s of summed wall time. Several ran concurrently. One pass with the selected encoder took 790.282 s.

## Calgary selection and next checkpoint

Trying the four RFC 0119 profiles added 55.951 s of summed candidate encode time. Keeping the smallest complete stream per member yielded 821,146 bytes. The selected encodes took 6.059 s and their decodes took 4.551 s. Peak RSS was 126,328 KiB for encoding and 48,672 KiB for decoding. Historical RFC 0054 decoder times exclude comparison. A strict win against 7-Zip PPMd needs another 39,016 bytes on Calgary and 9,621,658 bytes on enwik9. M3 needs another 58,450,415 bytes on enwik9.

[Per-file selection](../../benchmarks/reports/raw/2026-12-03-calibration-transfer-selection.tsv)

## Fresh workloads and repeated timings

Freeze the models before choosing these three Debian 13 files. They cover a legal text (AGPL-3.0, base-files 13.8+deb13u7), an ELF executable (openssl 3.5.7-1~deb13u3) and a TrueType font (DejaVuSans.ttf, fonts-dejavu-core 2.37-8). Use /usr/share/common-licenses/AGPL-3.0, /usr/bin/openssl and /usr/share/fonts/truetype/dejavu/DejaVuSans.ttf. Each input has its own complete stream. Pin to one logical CPU. Warm each profile once and then rotate all five profiles through five measured rounds after the enwik9 jobs finish. Use the median of each round's summed times and the largest measured peak RSS.

| Profile | Text bytes | Executable bytes | Font bytes | Encode MB/s | Decode and compare MB/s | Encode / decode peak KiB |
|---|---:|---:|---:|---:|---:|---:|
| TKA5 | 10,139 | 394,461 | 381,335 | 1.837 | 2.001 | 16,160 / 16,592 |
| TCF9 | 10,113 | 393,567 | 380,731 | 1.372 | 1.433 | 16,932 / 16,800 |
| TCS9 | 10,110 | 393,417 | 380,632 | 1.323 | 1.455 | 16,928 / 16,800 |
| TCH9 | 10,100 | 393,209 | 380,467 | 1.275 | 1.472 | 16,928 / 16,800 |
| TCD9 | 10,152 | 393,948 | 381,267 | 1.380 | 1.499 | 16,932 / 16,804 |

[All 90 fresh-input measurements](../../benchmarks/reports/raw/2026-12-03-calibration-transfer-fresh-repetitions.tsv)

![Complete three-file size against median throughput and measured peak decoder RSS](../../benchmarks/reports/2026-12-03-calibration-transfer-pareto.png)

Dotted lines join Pareto-efficient observations in each panel.

## Reproduction and limits

Use the [RFC 0112 build and benchmark commands](2026-12-02-rank-choice-tensor.md) at f4fbf2c for the original screens and c63debc for TCD9. Use the profile IDs above and [RFC 0115 input splits and Debian paths](2026-12-03-context-order-chains.md). Pin each codec to one logical CPU. Compile the standalone Rust runner using edition 2024, opt-level=3 and strip=symbols. Use an 8 GiB cgroup and two-CPU quota. The environment used Linux 6.18.57, Xeon Platinum 8573C, Rust 1.85.0, GCC 14.2.0 and Python 3.12.14. Hash streams with SHA-256 and compare each decoded output with cmp. Byte counts include framing, block checksums and payload. The model learns from decoded bits and transmits zero parameter bytes. Executables are excluded on both sides. Peak RSS is the largest process measurement. Screen and full enwik9 timings are single-run observations with concurrent jobs sharing the host. Timing differences require repeated measurements. All listed corpora have appeared in earlier project research.

The combined encoder/decoder executable with every research profile occupied 432,608 bytes in the stripped x86-64 build. The shared block-sort library occupied 165,512 bytes. The Python stream wrapper occupied 5,433 bytes and requires a system Python runtime. Each block uses the existing method and checksum framing.

## Next experiment

Keep the calibrated emissions frozen and measure how much the two previous rare outcomes contribute. Remove only the two history bits from the fine calibration table, then compare both chains on new corpora with the same block size. This would distinguish the value of outcome history from calibration by confidence and front byte.
