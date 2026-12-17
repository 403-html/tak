# A faster Large Corpus profile

## 1. Decision

[BF11](../../docs/rfcs/0228-compact-capacity.md) beat ZPAQ method 5 on
each Canterbury Large Corpus file in five comparisons. It produced
fewer bytes, encoded and decoded faster by median wall time, and
used less peak resident memory in both directions. The three files
total **2,124,140 bytes**, 28,968 below method 5. This is a
preliminary result on development data.

[MC12](2026-12-17-large.md) remains the smallest profile. BF11
spends 48,576 more bytes for lower time and memory on medium text.
Both profiles select the same four-symbol codec on E.coli. That
file's speed advantage over method 5 predates this experiment.
The new result is closing the remaining time and memory gaps on
**both text files**. No tensor, runtime search or external dictionary
was added. The standard CLI and TAK-C format are unchanged.

## 2. Matched comparisons

Every file includes all headers, checksums and decoder metadata.
Percent means output as a percentage of input. Each pair reports
encode/decode. Sum individual process wall times per round before
taking the median across rounds 1–5. The total is serial work even
though the two panels overlapped. Divide input bytes by median time
for decimal MB/s. Report the highest individual RSS in the five
rounds. CPU is the median of summed user and system time divided
by summed elapsed time per round. Round zero warms up. All outputs
passed byte comparison. All complete sizes repeated.

### Total

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| MC12 | 2,075,564 | 18.60 | 33.842/31.305 | 0.330/0.356 | 224428/220460 | 99.6/99.6 |
| BF11 | 2,124,140 | 19.03 | 13.523/13.609 | 0.825/0.820 | 117704/113708 | 99.6/99.6 |
| zpaq5 | 2,153,108 | 19.29 | 33.468/32.867 | 0.333/0.340 | 149336/148936 | 99.6/99.6 |

### E.coli

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| MC12 | 1,105,460 | 23.83 | 1.040/0.930 | 4.462/4.985 | 33716/33588 | 99.5/99.4 |
| BF11 | 1,105,460 | 23.83 | 0.908/0.919 | 5.111/5.046 | 33708/33592 | 100.0/99.7 |
| zpaq5 | 1,114,234 | 24.02 | 14.906/14.149 | 0.311/0.328 | 149336/148936 | 99.7/99.6 |

### bible.txt

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| MC12 | 646,086 | 15.96 | 20.915/18.695 | 0.194/0.216 | 224428/220460 | 99.7/99.5 |
| BF11 | 670,040 | 16.55 | 7.449/7.483 | 0.543/0.541 | 117704/113708 | 99.6/99.6 |
| zpaq5 | 672,566 | 16.62 | 10.353/11.655 | 0.391/0.347 | 141784/141768 | 99.6/99.6 |

### world192.txt

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| MC12 | 324,018 | 13.10 | 12.057/11.651 | 0.205/0.212 | 221104/218544 | 99.6/99.8 |
| BF11 | 348,640 | 14.10 | 5.284/5.060 | 0.468/0.489 | 114352/111792 | 99.7/99.7 |
| zpaq5 | 366,308 | 14.81 | 7.220/6.757 | 0.343/0.366 | 138584/138824 | 99.6/99.6 |

![Complete size against throughput and peak RSS](../../benchmarks/reports/2026-12-17-field-budget.svg)

[Raw measurements](../../benchmarks/reports/raw/2026-12-17-field-budget-measured.tsv)
· [Final build replay](../../benchmarks/reports/raw/2026-12-17-field-budget-replay.tsv)

## 3. Why eleven keys

The field predictor queries one tree per key twice per byte. Cutting
the tree budget alone leaves all 28 queries per nibble. Pruning keys
reduces lookups and mixer updates. The smaller model can spend more
memory per surviving context before its peak reaches method 5.

Use the following key definitions to reconstruct the screens.
Orders 0 through d are contiguous byte histories with depth through d.
W0 is the current word. W1 is the current word combined with the
previous word. W2 is the previous word combined with the preceding
byte. W3 is the current word combined with the older word. These are
MF12 entries 14 through 17. C is entry 13. F0 through F7 index
[the original field keys](../../benchmarks/runners/prefix_mix/fields.rs).
Order matters. Use full calibration unless marked lean, which keeps
the last three interaction rows. Start with 2^21 trees. Big uses
2^22. All use MF12's 4 MiB blocks, table addressing and arithmetic
coding. The isolated screen builds reused MF12 framing. Never decode
their output as ordinary MF12. The panel column identifies each build.

| Screen | Ordered keys after contiguous history | d | Calibration |
|---|---|---:|---|
| cap | unchanged MF12 | 8 | full |
| compact | C W0 W1 W2 W3 F0 F2 F3 F7 | 6 | full |
| lean16 | C W0 W1 W2 W3 F0 F2 F3 F7 | 6 | lean |
| full12 | W0 W1 W2 F0 F7 | 6 | full |
| lean12 | W0 W1 W2 F0 F7 | 6 | lean |
| leanSwap | W0 W1 W2 W3 F0 F3 F7 | 4 | lean |
| leanAge and leanAgeBig | W0 W1 W2 F0 F3 | 6 | lean |
| leanTen and leanTenBig | W0 W1 W2 W3 F3 | 4 | lean |
| leanElevenBig | W0 W1 W2 W3 F3 | 5 | lean |

[0225](../../docs/rfcs/0225-medium-pruning.md) reduced capacity
and removed keys. [0226](../../docs/rfcs/0226-compact-interactions.md)
selected lean16 by screen decode time among the size qualifiers.
Its temporary selector CF12 substituted SF12 for MF12. In the first
repeated panel CF12 won all five aggregate comparisons. It missed
method 5's bible.txt decode time and both world192.txt times.
Do not compare timings between panels as paired measurements.

### Total

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| MC12 | 2,075,564 | 18.60 | 34.732/35.408 | 0.321/0.315 | 224428/220464 | 99.7/99.6 |
| CF12 | 2,114,384 | 18.95 | 20.608/19.731 | 0.542/0.566 | 66608/62508 | 99.5/99.5 |
| zpaq5 | 2,153,108 | 19.29 | 32.293/30.470 | 0.346/0.366 | 149336/148936 | 99.6/99.7 |

### E.coli

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| MC12 | 1,105,460 | 23.83 | 1.110/1.125 | 4.179/4.123 | 33704/33588 | 100.0/99.3 |
| CF12 | 1,105,460 | 23.83 | 1.140/0.908 | 4.071/5.109 | 33704/33592 | 99.6/99.5 |
| zpaq5 | 1,114,234 | 24.02 | 12.962/12.958 | 0.358/0.358 | 149336/148936 | 99.7/99.6 |

### bible.txt

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| MC12 | 646,086 | 15.96 | 20.874/20.602 | 0.194/0.196 | 224428/220464 | 99.6/99.7 |
| CF12 | 666,384 | 16.46 | 11.508/10.820 | 0.352/0.374 | 66608/62508 | 99.7/99.7 |
| zpaq5 | 672,566 | 16.62 | 11.590/10.577 | 0.349/0.383 | 141848/141768 | 99.6/99.7 |

### world192.txt

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| MC12 | 324,018 | 13.10 | 14.069/13.807 | 0.176/0.179 | 221096/218544 | 99.6/99.4 |
| CF12 | 342,540 | 13.85 | 7.767/7.932 | 0.318/0.312 | 63144/60592 | 99.3/99.6 |
| zpaq5 | 366,308 | 14.81 | 6.760/6.937 | 0.366/0.357 | 138584/138824 | 99.7/99.7 |

![First panel tradeoffs](../../benchmarks/reports/2026-12-17-compact-fields.svg)

[First repeated panel](../../benchmarks/reports/raw/2026-12-17-compact-fields-measured.tsv)
· [First transfer panel](../../benchmarks/reports/raw/2026-12-17-compact-fields-transfer.tsv)

[0227](../../docs/rfcs/0227-field-budget.md) tried shorter histories.
Every variant lost on bible.txt. [0228](../../docs/rfcs/0228-compact-capacity.md)
doubled capacity. Ten keys still failed. Restoring order five in the
eleven-key arm saved 5,010 bytes over the larger ten-key model on
bible.txt. Both eleven and twelve passed the size screen. Freeze
eleven by the predeclared key-count rule.

<details>
<summary>Single-run screens with b for bible.txt and w for world192.txt</summary>

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| cap-b | 656,847 | 16.23 | 19.760/17.991 | 0.205/0.225 | 70764/66784 | 99.4/99.2 |
| cap-w | 333,275 | 13.47 | 12.651/14.507 | 0.196/0.170 | 67480/64876 | 99.6/98.1 |
| compact-b | 667,387 | 16.49 | 11.521/9.870 | 0.351/0.410 | 70872/66776 | 95.3/99.3 |
| compact-w | 343,410 | 13.88 | 7.619/6.902 | 0.325/0.358 | 67292/64844 | 98.7/94.7 |
| lean16-b | 666,384 | 16.46 | 10.707/8.925 | 0.378/0.453 | 66640/62428 | 99.3/99.6 |
| lean16-w | 342,540 | 13.85 | 7.312/6.646 | 0.338/0.372 | 63160/60508 | 99.6/99.6 |
| lean12-b | 674,803 | 16.67 | 8.053/8.952 | 0.503/0.452 | 66588/62552 | 99.4/99.4 |
| lean12-w | 354,148 | 14.32 | 5.402/6.756 | 0.458/0.366 | 63160/60632 | 99.7/99.0 |
| full12-b | 675,773 | 16.70 | 9.889/9.825 | 0.409/0.412 | 70816/66760 | 99.7/99.9 |
| full12-w | 355,176 | 14.36 | 6.347/7.335 | 0.390/0.337 | 67344/64792 | 99.9/99.6 |
| leanSwap-b | 676,526 | 16.72 | 8.054/8.876 | 0.503/0.456 | 66616/62520 | 99.0/98.8 |
| leanSwap-w | 352,978 | 14.27 | 5.013/5.356 | 0.493/0.462 | 63132/60628 | 99.3/99.3 |
| leanAge-b | 672,797 | 16.62 | 10.166/9.259 | 0.398/0.437 | 66628/62516 | 99.3/99.2 |
| leanAge-w | 353,320 | 14.28 | 6.993/7.289 | 0.354/0.339 | 63188/60600 | 99.5/99.4 |
| leanTen-b | 676,355 | 16.71 | 6.900/7.245 | 0.587/0.559 | 66440/62492 | 99.4/99.8 |
| leanTen-w | 355,186 | 14.36 | 4.431/4.863 | 0.558/0.509 | 63112/60488 | 99.3/99.5 |
| leanTenBig-b | 675,050 | 16.68 | 9.702/7.450 | 0.417/0.543 | 117572/113752 | 98.4/99.6 |
| leanTenBig-w | 353,501 | 14.29 | 6.694/6.060 | 0.370/0.408 | 114372/111836 | 99.0/98.7 |
| leanElevenBig-b | 670,040 | 16.55 | 7.580/7.948 | 0.534/0.509 | 117812/113688 | 99.5/99.4 |
| leanElevenBig-w | 348,640 | 14.10 | 4.987/5.446 | 0.496/0.454 | 114376/111800 | 99.5/98.9 |
| leanAgeBig-b | 671,980 | 16.60 | 7.980/8.225 | 0.507/0.492 | 117844/113580 | 99.2/99.6 |
| leanAgeBig-w | 351,691 | 14.22 | 5.097/5.524 | 0.485/0.448 | 114392/111832 | 99.2/99.9 |

[All screen rows](../../benchmarks/reports/raw/2026-12-17-compact-fields-screens.tsv).
Each pair of files ran simultaneously. Use these times only for screening.

</details>

## 4. Transfer and regressions

The MIME XML database and package status were reserved until BF11
selection. All other transfer files were regression checks by that
point. These rows are single samples. The log falls below the size
cutoff, so also compare the forced SF11 and MF12 methods. No screen
establishes a general speed ranking. The Calgary and standard
Canterbury rows sum separate files. All 29 artifacts matched the
[earlier hashes](2026-12-16-mixed.md).

| Method | Bytes | % | Seconds | MB/s | KiB | CPU % |
|---|---:|---:|---:|---:|---:|---:|
| version9.txt BF11 | 177,720 | 10.97 | 3.537/3.613 | 0.458/0.448 | 112556/110768 | 99.6/99.7 |
| version9.txt MC12 | 169,056 | 10.44 | 6.479/7.170 | 0.250/0.226 | 219208/217512 | 99.8/99.7 |
| version9.txt zpaq5 | 183,180 | 11.31 | 3.761/3.845 | 0.431/0.421 | 108312/108616 | 99.1/99.3 |
| UnicodeData.txt BF11 | 118,974 | 6.22 | 3.706/3.387 | 0.517/0.565 | 112840/111004 | 99.6/99.9 |
| UnicodeData.txt MC12 | 103,995 | 5.43 | 6.161/5.769 | 0.311/0.332 | 219696/217904 | 99.6/99.3 |
| UnicodeData.txt zpaq5 | 117,697 | 6.15 | 2.997/3.139 | 0.639/0.610 | 103768/104388 | 99.4/99.5 |
| doc.html BF11 | 118,558 | 6.62 | 3.621/2.712 | 0.494/0.660 | 112596/110796 | 99.7/99.7 |
| doc.html MC12 | 106,826 | 5.97 | 6.030/6.014 | 0.297/0.298 | 219440/217772 | 99.5/99.6 |
| doc.html zpaq5 | 122,564 | 6.85 | 3.091/3.474 | 0.579/0.515 | 103468/104264 | 99.6/99.7 |
| dpkg.log BF11 | 24,434 | 3.57 | 0.908/1.092 | 0.755/0.628 | 30280/29740 | 100.0/99.8 |
| dpkg.log MC12 | 24,434 | 3.57 | 0.921/0.961 | 0.744/0.713 | 30364/29640 | 100.0/99.1 |
| dpkg.log zpaq5 | 23,078 | 3.37 | 1.248/1.401 | 0.549/0.489 | 88760/88644 | 99.9/99.2 |
| dpkg.log SF11 | 24,736 | 3.61 | 1.062/0.882 | 0.645/0.777 | 110312/109640 | 99.2/100.0 |
| dpkg.log MF12 | 22,353 | 3.26 | 3.183/2.497 | 0.215/0.274 | 217032/216496 | 99.3/99.3 |
| xml-start BF11 | 454,709 | 21.68 | 5.329/4.266 | 0.394/0.492 | 113620/111444 | 99.8/99.6 |
| xml-start MC12 | 440,035 | 20.98 | 9.868/9.497 | 0.213/0.221 | 220456/218288 | 99.9/100.0 |
| xml-end BF11 | 442,710 | 21.11 | 4.347/4.032 | 0.482/0.520 | 113608/111528 | 99.6/99.8 |
| xml-end MC12 | 426,773 | 20.35 | 9.425/10.045 | 0.223/0.209 | 220372/218288 | 99.5/99.8 |
| freedesktop.org.xml BF11 | 145,882 | 5.86 | 3.702/4.025 | 0.672/0.618 | 34224/31664 | 99.4/99.0 |
| freedesktop.org.xml MC12 | 145,882 | 5.86 | 3.716/3.796 | 0.670/0.656 | 34132/31572 | 99.8/99.8 |
| freedesktop.org.xml zpaq5 | 141,004 | 5.67 | 5.502/6.004 | 0.452/0.414 | 137020/137652 | 99.6/99.7 |
| status BF11 | 197,842 | 13.05 | 2.691/2.933 | 0.563/0.517 | 112200/110748 | 99.6/99.4 |
| status MC12 | 189,359 | 12.49 | 6.137/5.760 | 0.247/0.263 | 219056/217432 | 99.9/100.0 |
| status zpaq5 | 207,595 | 13.70 | 3.861/3.685 | 0.392/0.411 | 107832/108396 | 99.7/99.5 |
| Calgary BF11 | 675,541 | 20.78 | 8.050/7.843 | 0.404/0.415 | 30888/29900 | 98.7/99.2 |
| Canterbury BF11 | 341,360 | 12.14 | 4.944/5.089 | 0.569/0.552 | 30936/30108 | 99.3/99.4 |

[Transfer raw rows](../../benchmarks/reports/raw/2026-12-17-field-budget-transfer.tsv)

The status file used SF11. It beat method 5 on bytes and both
times but used more memory. The MIME file used the unchanged MS12
route. It was larger than method 5. UnicodeData.txt also lost on
size, time and memory. The log lost on size, even with forced SF11.
BF11 produced larger files than MC12 on both XML windows. All
transfer sizes stayed below the 1.25 limit relative to MC12 or
the corresponding forced control. The per-file milestone does
not extend to arbitrary inputs.

## 5. Reproduction

Base 0c3c457 plus this change. Debian 13, Linux 6.18.64 x86-64, AMD
EPYC 9V74, two CPU quota, Rust 1.85.0, Python 3.12.14. Follow the
[Large Corpus setup](2026-12-17-large.md) for the inputs, dependencies
and 2 MiB enwik9 windows. Verify hashes before comparing. The additional
inputs use vim-common 2:9.1.1230-2+deb13u2, unicode-data 15.1.0-1,
texlive-base 2024.20250309-1, shared-mime-info 2.4-5+b2 and the
host's dpkg 1.22.22 files. Package status and install logs depend on
the local installation. Their exact bytes may be unavailable elsewhere.

Run from benchmarks/runners. Supply paths to libsais, ZPAQ, the Large
Corpus, Calgary and standard Canterbury. Run one worker on each
pinned panel with a 1,000,000,000-byte address limit per process.
The runner rotates method order, times whole commands using monotonic
time, and uses Linux wait4. Count startup, automatic selection, I/O
and temporary files in elapsed time. Exclude hashing, cmp and corpus
assembly. Count all stored bytes including ZPAQ archive metadata.
Exclude executables on both sides. The multi-profile research model
was 4,315,144 bytes. RSS is an individual peak, not a simultaneous
process group sum. Compare ZPAQ 7.15 with -method 5 -threads 1.

```bash
set -e
rustc --edition 2024 -O -C target-cpu=native block_run_model.rs -o /tmp/model
rustc --edition 2024 -O -C target-cpu=native compact_sort.rs -o /tmp/sort
bench() {
    taskset -c "$1" python3 target_bench.py "$libsais" /tmp/model /tmp/sort "$zpaq" "${@:2}"
}
bench 0 --profiles BF11,zpaq5,MC12 "$large/bible.txt" >bible.tsv &
job=$!
bench 1 --profiles BF11,zpaq5,MC12 "$large/E.coli" "$large/world192.txt" >rest.tsv
wait "$job"
bench 0 --screen --profiles BF11,MC12,zpaq5 /usr/share/vim/vim91/doc/version9.txt \
    /usr/share/unicode/UnicodeData.txt /usr/share/texlive/doc.html /var/log/dpkg.log >hold.tsv &
job=$!
bench 1 --screen --profiles SF11,MF12 /var/log/dpkg.log >forced.tsv
bench 1 --screen --profiles BF11 "$calgary"/* "$canterbury"/* >regression.tsv
bench 1 --screen --profiles BF11,MC12 xml-start xml-end >xml.tsv
wait "$job"
bench 1 --screen --profiles BF11,MC12,zpaq5 /usr/share/mime/packages/freedesktop.org.xml \
    /var/lib/dpkg/status >reserved.tsv
```

## 6. Remaining targets

The full [enwik9 result](2026-12-16-bounded-pipeline.md) stays at
161,628,789 bytes and 0.732/1.174 MB/s with 938,520/860,960 KiB
individual peaks. BF11 delegates above 8 MiB. No new full run.
Beating max6 needs 19,376,185 fewer bytes. Reaching M3 needs
31,628,790 fewer. [AUTO10](2026-12-14-nested.md) still leads
Calgary at 664,123 bytes, 0.227/0.222 MB/s and 217,640/216,736 KiB.
BF11 needs to save 11,419 bytes to take that lead. No dashboard
size change. The next test should isolate order five from the
larger table with a fixed eleven-key arm at both capacities.
