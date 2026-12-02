# A conditional tensor for returns to an older BWT run

RFC 0108 tested a rank-four interaction between the two most recent
distinct run bytes, conditioned on previous rank and length. RFC 0109
added a decoder-synchronized mixture. TBA8 is the additive control.
TBT8 enables the tensor. TBM9 combines their predictions online.
TBR4 is the retained classical codec. Every result below includes the
complete file header, block metadata, checksum, and arithmetic payload.
The models start with fixed parameters and learn from decoded bits.

## Complete artifact bytes

| Input | TBR4 | Additive | Fixed tensor | Adaptive mixture | Mixture saves over additive |
|---|---:|---:|---:|---:|---:|
| Calgary, 18 files | 869,058 | 865,602 | 865,736 | 865,420 | 182 |
| Two 16 MiB enwik9 windows | 7,061,042 | 7,025,806 | 7,024,078 | 7,023,888 | 1,918 |
| Silesia screen, three files | 20,947,186 | 20,820,187 | 20,815,566 | 20,815,316 | 4,871 |
| Silesia transfer, three files | 8,060,787 | 8,028,716 | — | 8,026,846 | 1,870 |

The fixed interaction missed its Calgary gate by 134 bytes against the
additive control. The mixture passed all group gates. The enwik9 windows
and screening corpora informed the mixture experiment. Samba, Reymont
and OOffice were reserved for its transfer check. All artifacts restored
their inputs byte for byte. These comparisons establish the incremental
value of adding the tensor expert to this additive decoder. Other
classical experts could also improve the additive prediction.

| TBM9 input | Encode s | Encode peak KiB | Decode and compare s | Decode peak KiB |
|---|---:|---:|---:|---:|
| Calgary | 1.078 | 14,272 | 1.010 | 14,532 |
| enwik9 windows | 3.498 | 92,504 | 2.421 | 93,528 |
| Silesia screen | 11.232 | 260,664 | 9.184 | 262,204 |
| Silesia transfer | 4.711 | 116,036 | 3.209 | 117,576 |

[Raw sizes, SHA-256, wall time, CPU time, and peak RSS for all methods](../../benchmarks/reports/raw/2026-12-02-conditional-run-tensor-screen.tsv)

## Calgary file selection

Adding TBA8 to the existing RFC 0103 selection gives 844,790 bytes.
Adding TBM9 saves another 170 bytes, for 844,620 bytes in total.
This saves 715 bytes over the previous TAK selection and 41,096 bytes
over stock single-threaded xz. The fixed tensor failed its gate and was
excluded from selection. Selected encode times sum to 3.500 s,
and selected decode times sum to 1.572 s. Peak RSS is 126,328 KiB and
48,672 KiB respectively. The older RFC 0054 decoder times exclude the
byte comparison. Searching both new profiles cost 2.371 s of additional
encode time on this run. Selection reuses previously measured candidates.

[Per-file choices and selected-stream costs](../../benchmarks/reports/raw/2026-12-02-conditional-run-tensor-selection.tsv)

## Reproduction

Use base b9900ff plus the two RFCs in this change. Build libsais and
the Rust runner with the [RFC 0101 commands](../../docs/rfcs/0101-adaptive-bwt-runs.md).
Use Rust 1.85.0, GCC/G++ 14.2.0, Python 3.12.14 and Linux 6.18.57.
Run one thread per process on a Xeon Platinum 8573C with a two-CPU
quota and 8 GiB cgroup memory limit. Pin concurrent jobs to separate cores.
Timing is descriptive, from one measured run per input and profile.

For each profile and input, start with unused output paths. Use the
18 [Calgary inputs](2026-11-30-raster-column-scan.md), enwik9 offsets
374931456 and 874971136 with 16777216 bytes at each, and Silesia
dickens, nci, mozilla. For the transfer group use samba, reymont and
ooffice. Supply the original byte count as BYTES. Wrap encode and the
combined decode-and-compare command separately with measure.py --cpu-time.
Count physical bytes with stat. The decoder reads the profile from the header.

```console
python3 benchmarks/runners/block_runs.py encode ./libsais.so ./block-run-model INPUT ARTIFACT PROFILE
python3 benchmarks/runners/block_runs.py decode ./libsais.so ./block-run-model ARTIFACT RESTORED BYTES
cmp INPUT RESTORED
```

The final runner reproduced all four screened book1 artifact hashes.
The cross-platform Rust test uses the RFC 0109 vector to check the
arithmetic decoder after the BWT step. Full-corpus round trips in
this report also execute the inverse BWT and compare original bytes.

## Full enwik9 verification

| Profile | Complete bytes | Encode s | MB/s | Encode peak KiB | Decode and compare s | MB/s | Decode peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| TBA8 | 195,526,850 | 131.079 | 7.629 | 714,840 | 144.179 | 6.936 | 694,604 |
| TBM9 | 195,474,552 | 119.510 | 8.367 | 714,832 | 134.658 | 7.426 | 694,624 |

Both profiles restored all 1,000,000,000 bytes. Adding the tensor expert saved 52,298 bytes (0.0267%) over the additive control. The total improvement over TBR4 was 1,502,649 bytes. Tuned xz was 3,960,984 bytes larger. The strict M3 target requires saving another 65,474,553 bytes. Concurrent validation jobs shared the CPU quota during part of the full runs. Wall times include scheduler contention.

[Raw full-corpus measurements](../../benchmarks/reports/raw/2026-12-02-conditional-run-tensor-enwik9.tsv)
