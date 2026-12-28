# Does knowing how runs cluster help DH01?

## 1. Decision

Keep DH01. The smallest candidate saved 98 bytes on 949,160 complete
bytes across three enwik9 windows. We required 950 bytes. All 39
round trips matched exactly. Stop before the endpoints, Calgary and
full enwik9. No evidence here changes the benchmark standings.

At integer precision the joint table beat the rank-two tensor by 47
bytes. With 12 fractional bits the tensor beat the table by 32 bytes.
The initial cross-precision difference of 87 bytes confounded the model
with the smoothing strength. Matching the scale controls the added
half-count, although the estimated masses can still differ. The tensor
used less than half the table trial's peak RSS. The original DH01 used
less memory than either. This comparison does not establish a general
rank limit or justify a larger rank.

[Recent length histories](../../docs/rfcs/0301-length-windows.md)
saved 59 bytes when pooled. [Implicit updates](../../docs/rfcs/0302-implicit-update.md)
added 14 bytes and made decoding about 53% slower in this screen.
Do not combine these small deltas as if they were independent.

[RFC 0303](../../docs/rfcs/0303-return-symbol.md) followed up on a
[conditional independence check](../../benchmarks/reports/raw/2026-12-28-return.tsv).
Of 1,503,855 triples, 373,624 returned to the earlier symbol. The
product of the two empirical marginals within each front and length
class predicted only 117,369. Encoding returns as their own outcome
improved the integer tensor by nine bytes, but pooling the classes
saved another nine. The existing rank coder can already identify
returns at rank one. The large discrepancy in the isolated model
did not translate into a large improvement in the complete codec.

Next measure residual coding cost by rank, run length and piece on
the actual full sorted column. Check whether enough cost is concentrated
in a specific decision to justify another model before changing rank.

## 2. Measurements

[Raw rows and SHA-256 digests](../../benchmarks/reports/raw/2026-12-28-successors.tsv).
One preliminary observation per file and arm. Sum complete file bytes
and times. Divide 6 decimal MB by elapsed seconds. CPU is summed CPU
seconds as percent of wall time. Use the highest RSS across files.
Paired columns give encode/decode. Timings are screening data only.

| Arm | Panel | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model executable bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| base | dev | 949160 | 6.243/5.940 | 0.961/1.010 | 37824/37588 | 99.8/99.8 | 4711040 |
| joint | dev | 949062 | 6.366/6.297 | 0.943/0.953 | 80208/80160 | 99.8/99.9 | 4709504 |
| tensor | dev | 949149 | 6.287/5.903 | 0.954/1.016 | 38820/38580 | 99.8/99.9 | 4709536 |
| integer | dev | 949109 | 6.505/6.050 | 0.922/0.992 | 38580/38688 | 99.8/99.8 | 4709560 |
| precise | dev | 949181 | 6.178/5.915 | 0.971/1.014 | 80240/80172 | 99.9/99.8 | 4709488 |
| symbol | dev | 949143 | 6.480/5.985 | 0.926/1.003 | 44092/43860 | 99.8/99.9 | 4709336 |
| geometry | dev | 949151 | 6.490/6.165 | 0.924/0.973 | 44080/43968 | 99.8/99.8 | 4709296 |
| pooled | dev | 949101 | 6.193/6.065 | 0.969/0.989 | 44076/43948 | 99.8/99.7 | 4709336 |
| newton | dev | 949174 | 9.277/9.066 | 0.647/0.662 | 37588/37696 | 99.9/99.8 | 4711528 |
| fixedstep | dev | 951005 | 5.792/5.639 | 1.036/1.064 | 37716/37580 | 99.9/99.8 | 4711480 |
| bound | dev | 949180 | 9.193/9.219 | 0.653/0.651 | 37820/37476 | 99.9/99.8 | 4711520 |
| single | dev | 949091 | 6.096/5.799 | 0.984/1.035 | 38704/38604 | 99.9/99.8 | 4709528 |
| double | dev | 949100 | 6.152/5.685 | 0.975/1.055 | 38828/38720 | 99.8/99.8 | 4709520 |

[Full enwik9](2026-12-28-inplace.md) remains at 161,425,272 bytes,
0.725/1.505 MB/s and 937,968/827,952 KiB. Beating max6 needs
19,172,668 fewer bytes. M3 needs 31,425,273. [Calgary AUTO11](2026-12-17-lags.md)
retains its 54,455-byte lead at 660,063 bytes, 0.203/0.208 MB/s
and 217,660/216,764 KiB. No extrapolation from windows.

## 3. Reproduction

Use commit 5b7e483. Each [0300](2026-12-28-0300.patch),
[0301](2026-12-28-0301.patch) or [0302](2026-12-28-0302.patch)
patch applies separately to a disposable clean copy. Never use these
unmarked patches with normal files. Apply private identifiers as below
before building. A patch alone changes the RMG0 probability schedule.
No decoder in the main tree changes.

| Trial | Patch | Rust cfg | Private suffix |
| --- | --- | --- | --- |
| joint | 0300 | joint | J30 |
| tensor | 0300 | tensor | T30 |
| integer | 0300 | tensor | i30 |
| precise | 0300 | joint | p30 |
| symbol | 0301 | symbol | s31 |
| geometry | 0301 | geometry | g31 |
| pooled | 0301 | pooled | p31 |
| newton | 0302 | newton | n32 |
| fixedstep | 0302 | fixedstep | f32 |
| bound | 0302 | bound | b32 |
| single | 0300 then 0303 | single | s33 |
| double | 0300 then 0303 | double | d33 |

For single and double first apply 0300, then apply the
[0303 patch](2026-12-28-0303.patch) in a second git apply command.
The second patch includes the integer shift.
For integer change the contraction shift from 12 to 24.
For precise change the joint weights from [4096, 0] to [16777216, 0].
For base skip patch, replacements and cfg. Use DH01. For every other
arm set number, cfg and suffix from the table. Use Bash on Linux.

```bash
git apply "research/experiments/2026-12-28-$number.patch"
cd benchmarks/runners
# Make the precision edit above for integer or precise.
sed -i "s/DH01/D$suffix/g;s/RMG1/R$suffix/g" token_sort.rs wide_runs.py
rustc --edition 2024 -O -C target-cpu=native --cfg "$cfg" block_run_model.rs -o model
rustc --edition 2024 -O compact_sort.rs -o sort
export TAK_WIDE_SPLIT=1 TAK_WIDE_WORKERS=1
run_trial() {
    prlimit --as=1000000000:1000000000 python3 -c \
        'import wide_runs as w; w.SPLIT_THRESHOLD=0; w.main()' "$@"
}
run_trial encode . ./model ./sort "$input" "$artifact" "D$suffix"
run_trial decode . ./model ./sort "$artifact" "$restored" 2000000
cmp "$input" "$restored"
```

Use new output names. Each input is 2,000,000 bytes starting at
100,000,000, 500,000,000 or 900,000,000 bytes in enwik9, in order.
These familiar development windows do not establish transfer.
Use Rust 1.85.0, Python 3.12.14, Linux 6.18.64 x86-64 on AMD EPYC
9V74, two CPU quota. One worker, one pass, no search. Each process
inherits the decimal GB address limit. Measure monotonic time from
Python process launch to exit. Use wait4 user and system times and
maximum child RSS. Exclude external cmp and hashes. The measured
launcher imports the corresponding isolated runner directory before
setting the split threshold. No extra model data or executable bytes
are in the size comparison. Report the model binary size separately.
