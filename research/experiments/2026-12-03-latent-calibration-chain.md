# A three-state tensor train for persistent probability errors

For each rank or length probability bin, TCH3 carries a distribution over
three calibration states between successive visits to that bin. The
hidden-state matrix product measures how the earlier outcomes change
the next prediction. TLT2 is the exact memoryless ablation. TCS3 tracks
a signed scalar error in the same bins. Both candidates use the same
adaptive gate and the same underlying TLT2 decoder. All state is causal.
The new model requires zero transmitted parameter bytes.

## Complete artifact sizes

| Group | Memoryless TLT2 | Scalar TCS3 | Chain TCH3 | Chain saves over scalar |
|---|---:|---:|---:|---:|
| Calgary | 848,093 | 844,262 | 843,550 | 712 |
| enwik9 windows | 6,875,350 | 6,872,503 | 6,862,752 | 9,751 |
| Silesia | 20,468,669 | 20,464,071 | 20,418,525 | 45,546 |
| transfer | 4,334,334 | 4,331,146 | 4,324,149 | 6,997 |
| Canterbury | 489,404 | 487,124 | 486,742 | 382 |

The x-ray and xml files form the two-file transfer group. The additional Canterbury comparison covers all 11 members. These corpora have appeared in earlier project research. The scalar and chain settings were fixed before this comparison. All artifacts passed byte comparison.

| TCH3 group | Encode s | Encode peak KiB | Decode and compare s | Decode peak KiB |
|---|---:|---:|---:|---:|
| Calgary | 1.615 | 14,296 | 1.583 | 14,560 |
| enwik9 windows | 6.625 | 92,528 | 5.746 | 93,552 |
| Silesia | 19.916 | 260,680 | 17.385 | 262,232 |
| transfer | 3.954 | 51,888 | 3.579 | 52,928 |
| Canterbury | 2.023 | 15,572 | 2.071 | 16,168 |

[All input digests, sizes, CPU and wall times, and peak RSS](../../benchmarks/reports/raw/2026-12-03-latent-calibration-chain-screen.tsv)

## Full enwik9

| Profile | Bytes | Encode s | MB/s | Peak KiB | Decode and compare s | MB/s | Peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| TLT2 | 190,823,588 | 159.381 | 6.274 | 713,704 | 119.230 | 8.387 | 693,940 |
| TCS3 | 190,776,822 | 246.314 | 4.060 | 713,704 | 154.238 | 6.483 | 693,936 |
| TCH3 | 190,626,047 | 289.413 | 3.455 | 713,664 | 174.391 | 5.734 | 693,912 |

TCH3 saved 197,541 bytes against its memoryless ablation and 150,775 bytes against scalar calibration. Across RFCs 0110–0113 the new complete artifact saved 4,848,505 bytes against the previous 195,474,552-byte project record. The all-tensors-disabled RFC 0112 profile TLB0 used 256,676 more bytes. Comparisons against these different controls overlap. Tuned xz used 8,809,489 more bytes. The strict M3 target needs another 60,626,048 bytes.

[Full-corpus raw rows](../../benchmarks/reports/raw/2026-12-03-latent-calibration-chain-enwik9.tsv)

## Calgary selection

Adding the two candidate profiles to the RFC 0112 selection yields 827,892 bytes. This is 57,824 bytes below stock xz -9 -T1. Trying the two extra profiles cost 3.186 s of summed encode time. Encoding only the selected artifacts took 3.149 s. Decoding them took 1.722 s. Peak RSS was 126,328 KiB for encoding and 48,672 KiB for decoding. Older RFC 0054 decoder times exclude comparison.

[Selection by file](../../benchmarks/reports/raw/2026-12-03-latent-calibration-chain-selection.tsv)

## Repeated xml timings

Warm up each profile once, then rotate order through five measured rounds on one pinned CPU. Report median wall time and maximum measured RSS.

| Profile | Bytes | Encode s | Decode and compare s | Encode / decode peak KiB |
|---|---:|---:|---:|---:|
| TLT2 | 402,446 | 0.433 | 0.315 | 36,684 / 37,340 |
| TCS3 | 401,595 | 0.459 | 0.380 | 36,688 / 37,340 |
| TCH3 | 400,985 | 0.476 | 0.447 | 36,688 / 37,340 |

[Individual repetitions](../../benchmarks/reports/raw/2026-12-03-latent-calibration-chain-xml-repetitions.tsv)

## Reproduction and limits

Use the [RFC 0112 input splits and build instructions](2026-12-02-rank-choice-tensor.md)
with commit 80d6dc0 plus RFC 0113. Use TCS3 and TCH3 as the profile
arguments. Reuse the matching RFC 0112 TLT2 input and artifact digests
for the original screens and full enwik9. Rerun TLT2 for the additional
Canterbury and repeated xml comparisons. Count headers, checksums and all
payload bytes. As in the xz reference runs, decoder executable size is
outside the artifact accounting.

Linux 6.18.57, Xeon Platinum 8573C, Rust 1.85.0, GCC/G++ 14.2.0 and
Python 3.12.14. One pinned logical CPU per codec process, two-CPU quota,
8 GiB cgroup memory limit. Record encode and decode-and-compare with
measure.py --cpu-time. The full enwik9 runs overlapped on separate
logical CPUs with some validation work sharing the quota. Those wall
times are single measurements. The repeated xml comparison measures
the cost on a smaller input under the same conditions for all profiles.
The chain also has a classical hidden Markov interpretation. The result
establishes an advantage over the two specified controls on these inputs.
