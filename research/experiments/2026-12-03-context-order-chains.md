# Switching between context orders in a tensor train

TCX4 predicts each rank or run-length bit from three context orders in the sorted block. A rank-three tensor train carries the posterior probability of each order across predictions. Every profile shares the underlying TLT2 rank and length predictors, including their earlier tensor components. TCI4 has the same count tables and emissions, with fixed mixture weights. TCH3 is the previous accepted tensor profile. Each block starts from fixed parameters, so the file carries no learned weights.

RFC 0115 partitions the same chains by the number of observations in the deeper context. TKH5 carries a posterior within each partition. TKA5 uses the same partitions and slowly adapts the mixture coefficients. TCA4 applies the same slow update to the original 64 lanes. Its comparison with TCX4 changes only the update rule.

## Complete artifact sizes

| Group | Prior TCH3 | Fixed TCI4 | Chain TCX4 | Adaptive TKA5 | Partitioned chain TKH5 | Matched adaptive TCA4 |
|---|---:|---:|---:|---:|---:|---:|
| Calgary | 843,550 | 839,587 | 836,268 | 836,550 | 836,213 | 836,242 |
| enwik9 windows | 6,862,752 | 6,842,393 | 6,805,013 | 6,802,173 | 6,804,357 | 6,803,042 |
| Silesia | 20,418,525 | 20,541,227 | 20,228,546 | 20,224,879 | 20,232,048 | 20,226,711 |
| transfer | 4,324,149 | 4,338,490 | 4,288,333 | 4,278,427 | 4,287,016 | 4,278,828 |
| Canterbury | 486,742 | 496,231 | 481,606 | 482,228 | 481,600 | 481,997 |

All 36 inputs restored exactly under all six profiles. The transfer group contains x-ray and xml. Canterbury contains 11 files. Earlier project experiments used these corpora. The comparisons test transfer across inputs with fixed settings. The Debian panel below tests three previously unused inputs.

| TCX4 group | Encode s | Encode MB/s | Decode and compare s | Decode MB/s | Encode / decode peak KiB |
|---|---:|---:|---:|---:|---:|
| Calgary | 2.636 | 1.234 | 2.602 | 1.250 | 15,008 / 14,880 |
| enwik9 windows | 17.448 | 1.923 | 23.068 | 1.455 | 92,524 / 93,552 |
| Silesia | 46.832 | 2.028 | 29.841 | 3.182 | 260,684 / 262,228 |
| transfer | 6.813 | 2.028 | 6.483 | 2.132 | 51,896 / 52,924 |
| Canterbury | 1.137 | 2.473 | 1.205 | 2.333 | 15,572 / 16,164 |

[Individual measurements for every profile](../../benchmarks/reports/raw/2026-12-03-context-order-chains-screen.tsv)

## Full enwik9

| Profile | Bytes | Encode s | MB/s | Peak KiB | Decode and compare s | MB/s | Peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| TCH3 | 190,626,047 | 289.413 | 3.455 | 713,664 | 174.391 | 5.734 | 693,912 |
| TCI4 | 190,202,048 | 470.919 | 2.124 | 713,556 | 190.016 | 5.263 | 693,868 |
| TCX4 | 188,861,292 | 564.741 | 1.771 | 713,228 | 207.997 | 4.808 | 693,652 |
| TKA5 | 188,807,134 | 306.736 | 3.260 | 713,096 | 202.396 | 4.941 | 693,656 |
| TCA4 | 188,813,913 | 471.733 | 2.120 | 713,100 | 371.382 | 2.693 | 693,648 |

The persistent chain saved 1,340,756 bytes over fixed weights with identical emissions, and 1,764,755 bytes over the prior record. The adaptive control was included on full enwik9 because it won on the two windows. The gap between TCX4 and TKA5 was 54,158 bytes in favor of TKA5. With the same 64 lanes, the update rule alone gave 47,379 fewer bytes to TCA4. The full-corpus winner needs 9,978,378 fewer bytes to beat 7-Zip PPMd and 58,807,135 fewer to pass M3.

[Full enwik9 measurements](../../benchmarks/reports/raw/2026-12-03-context-order-chains-enwik9.tsv)

## Calgary selection

Adding TCX4 and its three measured controls to the prior selection produced 822,453 bytes, a saving of 5,439 bytes. Ties keep the earlier artifact. The four additional candidate encodes took 16.893 s in total. Running only the selected encoders took 5.464 s. Decoding took 4.456 s. Peak RSS was 126,328 KiB for encoding and 48,672 KiB for decoding. Historical RFC 0054 decoder times exclude byte comparison. The strict PPMd checkpoint needs 40,323 fewer bytes here.

[Per-file choices and hashes](../../benchmarks/reports/raw/2026-12-03-context-order-chains-selection.tsv)

## Repeated xml comparison

Rotate profile order on one pinned CPU. Exclude round zero as warm-up. Times are medians across five runs. Memory is the highest observed peak.

| Profile | Bytes | Encode MB/s | Decode and compare MB/s | Encode / decode peak KiB |
|---|---:|---:|---:|---:|
| TCH3 | 400,985 | 9.934 | 12.696 | 36,708 / 37,352 |
| TCI4 | 400,464 | 9.208 | 11.859 | 36,708 / 37,348 |
| TCX4 | 398,129 | 9.429 | 11.109 | 36,708 / 37,348 |
| TKA5 | 397,988 | 9.305 | 10.187 | 36,708 / 37,356 |

[Raw repetitions](../../benchmarks/reports/raw/2026-12-03-context-order-chains-xml-repetitions.tsv)

![Complete xml artifact size against throughput and decoder memory. Dotted lines join Pareto-efficient observations.](../../benchmarks/reports/2026-12-03-context-order-chains-xml.png)

## Fresh general-purpose inputs

After freezing both models, run every file in a three-file Debian 13 sample. The inputs were chosen to cover a rule database, an ELF executable and a structured document. This small panel has no role in selecting model settings.

| File | TCH3 bytes | TCI4 bytes | TCX4 bytes | TKA5 bytes | TCA4 bytes | TCX4 encode / decode MB/s | TCX4 encode / decode peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| tzdata.zi | 21,581 | 21,463 | 21,382 | 21,401 | 21,394 | 0.594 / 0.584 | 14,112 / 13,984 |
| dash | 59,650 | 59,283 | 58,877 | 58,907 | 58,870 | 0.493 / 0.498 | 14,624 / 14,624 |
| freedesktop.org.xml | 202,298 | 201,897 | 200,466 | 200,317 | 200,344 | 3.343 / 4.268 | 22,780 / 23,420 |

Use /usr/share/zoneinfo/tzdata.zi from tzdata 2026c-0+deb13u1, /usr/bin/dash from dash 0.5.12-12 and /usr/share/mime/packages/freedesktop.org.xml from shared-mime-info 2.4-5+b2 (amd64). Each encode and decode is a single screening run.

[Input hashes, timings, peak memory and artifact hashes](../../benchmarks/reports/raw/2026-12-03-context-order-chains-debian.tsv)

## Reproduction and limits

Use the [RFC 0112 build, input splits and encode/decode commands](2026-12-02-rank-choice-tensor.md) with the codec sources at eee9bc1 (801b750 for the four original profiles). Pass the profile from the tables. Use fresh output paths. Count complete standalone streams including headers, parameters and checksums. Executables are excluded for all methods. Record SHA-256 and compare each restored file with its original using cmp. Include comparison time in decoder measurements. Each run used a single-threaded codec on Linux 6.18.57, Xeon Platinum 8573C, Rust 1.85.0, GCC/G++ 14.2.0 and Python 3.12.14. The host allocation had two CPUs and 8 GiB. The full-corpus encoders overlapped with other jobs pinned to the same CPUs. Interpret the wall times as descriptive. CPU user and system times in each raw row distinguish codec work from scheduling delay. Reuse the committed RFC 0113 TCH3 rows for the original screens and full enwik9. Timings outside the repeated xml trial are single-sample screening measurements. Peak RSS is the largest process measurement from the runner. On this host the combined research model executable was 416,224 bytes (420,320 with the TCA4 control), libsais.so was 165,512 bytes and the final Python framing script was 5,177 bytes. These components require the system Python runtime and standard libraries. New profiles use the existing four-byte method field and transmit zero learned parameter bytes.

## Contribution of the inherited tensor predictors

TKO5 keeps the winning TKA5 context tables, support partitions and update rule. It switches the underlying rank and length predictors to the RFC 0112 all-additive control. A positive saving favors the hybrid.

| Group | All-additive bytes | Hybrid bytes | Hybrid saves | All-additive encode / decode and compare s | All-additive peak encode / decode KiB |
|---|---:|---:|---:|---:|---:|
| Calgary | 836,971 | 836,550 | +421 | 3.866 / 3.796 | 14,312 / 14,696 |
| enwik9 windows | 6,803,634 | 6,802,173 | +1,461 | 19.919 / 20.261 | 92,544 / 93,564 |
| Silesia | 20,236,471 | 20,224,879 | +11,592 | 102.471 / 52.772 | 260,692 / 262,240 |
| transfer | 4,280,237 | 4,278,427 | +1,810 | 13.334 / 9.114 | 51,920 / 52,940 |
| Canterbury | 482,869 | 482,228 | +641 | 2.372 / 2.422 | 15,592 / 16,180 |
| Debian | 281,207 | 280,625 | +582 | 1.154 / 0.862 | 22,780 / 23,524 |
| enwik9 | 188,820,886 | 188,807,134 | +13,752 | 265.220 / 162.046 | 713,224 / 693,644 |

The inherited predictors saved 13,752 bytes on full enwik9 (0.0073%). The complete hybrid saved 1,818,913 bytes over the previous TAK record. These comparisons have different controls. The 1.82 MB improvement cannot be attributed entirely to tensor components.

[All-additive measurements and paired size differences](../../benchmarks/reports/raw/2026-12-03-context-order-chains-all-additive.tsv)

## Decision

Retain TCX4 for research. RFC 0115 missed its all-group acceptance rule on the enwik9 windows. Close the support-partitioned chain experiment. TKA5 uses a classical mixture on the inherited tensor predictors with access to the same causal context tables. A three-state hidden Markov filter and this tensor train describe the same computation. These measurements isolate the benefit of carrying past evidence with the specified emissions. A useful next experiment is to test whether transition persistence should vary with disagreement among the three predictions, against a classical adaptive mixture with the identical disagreement signal.
