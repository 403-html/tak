# Reversible substitutions before the global sort

## 1. Outcome

Accept DH01 as a research size record for enwik9. Keep AUTO11
for Calgary. No CLI change. This is a classical transform.
The small tensor trial in RFC 0282 did not pay for case data.

| enwik9 | Complete bytes | Encode/decode MB/s | Peak process KiB |
| --- | ---: | ---: | ---: |
| [ZPAQ max6](../../benchmarks/reports/2026-12-14-max6.md) | 142,252,605 | 0.296/0.267 | 15713704/14737360 |
| DH01, staged screen | 161,425,272 | 0.730/1.106 | 938020/824848 |
| [RMG1](2026-12-16-bounded-pipeline.md) | 161,628,789 | 0.732/1.174 | 938520/860960 |

DH01 saved 203,517 bytes (0.126%) after metadata. The
95,859,621 bytes removed before sorting mostly represented
redundancy RMG1 already captured. One run with separate
stage clocks cannot establish a speed or RAM improvement.
The earlier controls use different timing boundaries.
Max6 ran on different hardware with a larger memory budget.

The next checkpoint M2g requires another 19,172,668 bytes
to beat max6. M3 needs 31,425,273 bytes to get below 130 MB.
Test whether scoring a replacement by the change in its
neighboring byte distributions predicts final savings better
than counting bytes removed. Freeze that rule before another
full run. Keep the same decoder and charge each entry.

## 2. Development evidence

[Raw runs](../../benchmarks/reports/raw/2026-12-21-collation.tsv)
include 146 exact byte comparisons. These are preliminary
single observations. No speed rankings. Sizes count every
artifact byte, including checksums, dictionaries, markers and
case corrections. No executable costs or external model.
Compare each arm against RMG1, forced even on small inputs
to isolate the transform. No file names or trial encoding
in the selection rule.

Sum wall times and input bytes across each panel. Pairs
give encode/decode. Rates are decimal MB/s. CPU is summed
user and system time divided by total wall time as a percent
of one core. RSS is the maximum Linux wait4 result for a job
in KiB, not a simultaneous process sum. Include startup, I/O,
transformation, sorting and codec integrity checks. External
byte comparison and SHA-256 are outside timing. Two pinned
panels sometimes ran together. The final Rust screens overlapped
compilation and the full sort. CPU shares varied substantially.

### Three 2,000,000-byte enwik9 windows

Read from decimal offsets 100, 500 and 900 million. Treat
each as a separate file with its own dictionary and sort.
These raw windows precede the sorts that gave w1, w5 and w9
in the earlier rank experiments.

| Method | Bytes | % input | Wall s | MB/s | Peak RSS KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust | 949,160 | 15.82 | 13.578/10.697 | 0.442/0.561 | 48184/47920 | 55.7/63.3 |
| high | 949,259 | 15.82 | 7.661/6.668 | 0.783/0.900 | 88184/46664 | 99.8/97.9 |
| tokens | 949,274 | 15.82 | 7.330/6.259 | 0.819/0.959 | 88164/47852 | 99.7/99.6 |
| low | 949,274 | 15.82 | 7.425/6.535 | 0.808/0.918 | 88184/47788 | 99.8/97.8 |
| base | 952,176 | 15.87 | 7.249/6.111 | 0.828/0.982 | 41040/40864 | 99.3/99.0 |
| normal | 952,176 | 15.87 | 7.326/5.815 | 0.819/1.032 | 41036/40904 | 99.1/99.8 |
| odd | 952,237 | 15.87 | 7.007/5.439 | 0.856/1.103 | 41260/41136 | 97.8/99.9 |
| explicit | 952,406 | 15.87 | 5.942/5.386 | 1.010/1.114 | 40576/38560 | 99.8/99.7 |
| white | 953,037 | 15.88 | 7.217/5.638 | 0.831/1.064 | 40940/40864 | 97.9/99.6 |
| dual | 953,168 | 15.89 | 6.103/5.555 | 0.983/1.080 | 38580/38928 | 99.8/99.7 |
| alt | 954,494 | 15.91 | 7.176/5.577 | 0.836/1.076 | 41040/41024 | 99.4/99.2 |
| allrun | 955,072 | 15.92 | 6.981/6.327 | 0.860/0.948 | 85220/47920 | 99.8/99.7 |
| space | 955,225 | 15.92 | 7.520/6.248 | 0.798/0.960 | 41036/41008 | 99.2/99.4 |
| near | 958,501 | 15.98 | 7.185/5.822 | 0.835/1.031 | 43212/43184 | 99.7/98.9 |
| adj | 960,282 | 16.00 | 6.802/5.963 | 0.882/1.006 | 40920/40684 | 99.7/99.3 |
| sep | 961,296 | 16.02 | 7.404/6.548 | 0.810/0.916 | 91648/47552 | 99.6/99.1 |
| joint | 961,616 | 16.03 | 7.142/6.481 | 0.840/0.926 | 38592/38356 | 99.6/99.2 |
| word | 963,466 | 16.06 | 7.071/6.464 | 0.849/0.928 | 81792/83748 | 99.7/99.2 |
| freq | 965,455 | 16.09 | 6.921/5.893 | 0.867/1.018 | 40772/40628 | 99.7/99.5 |
| mps | 968,901 | 16.15 | 7.965/6.387 | 0.753/0.939 | 38472/38448 | 99.4/99.2 |
| grad | 968,965 | 16.15 | 7.698/6.408 | 0.779/0.936 | 38476/38252 | 99.4/99.6 |
| past | 981,210 | 16.35 | 7.426/6.258 | 0.808/0.959 | 38592/38324 | 99.3/99.4 |

### First and last MiB of enwik9

| Method | Bytes | % input | Wall s | MB/s | Peak RSS KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust | 521,577 | 24.87 | 14.884/14.471 | 0.141/0.145 | 44500/44388 | 33.4/33.2 |
| high | 521,857 | 24.88 | 3.937/3.894 | 0.533/0.539 | 51736/42428 | 98.8/99.7 |
| tokens | 522,188 | 24.90 | 3.588/3.580 | 0.584/0.586 | 51456/45244 | 98.8/99.0 |
| base | 523,109 | 24.94 | 3.021/2.971 | 0.694/0.706 | 38492/38592 | 98.9/99.8 |

### Calgary, 18 independent files

| Method | Bytes | % input | Wall s | MB/s | Peak RSS KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust | 786,593 | 24.19 | 18.636/15.904 | 0.174/0.204 | 51540/51540 | 46.9/49.2 |
| high | 786,705 | 24.20 | 8.238/7.218 | 0.395/0.450 | 51644/51628 | 99.6/99.5 |
| base | 788,675 | 24.26 | 6.369/5.806 | 0.511/0.560 | 51536/51420 | 99.5/99.1 |
| tokens | 796,381 | 24.49 | 7.558/7.520 | 0.430/0.432 | 51488/51488 | 99.6/99.8 |

The Rust rule saved 1,293 bytes on book1 and 783 on book2.
Five files shrank, six grew and seven tied. The largest
increase was 25 bytes on trans. Every transferred result
stayed under 1.25 times the RMG1 control. The regular
[AUTO11](2026-12-17-lags.md) policy is still preferable for
Calgary at 660,063 bytes, 0.203/0.208 MB/s and peak RSS
217,660/216,764 KiB. It beats max6 by 54,455 bytes.
These panels were used before. They check regression and
cannot establish independent generalization.

## 3. What changed

### Markers and separate case data

[0280](../../docs/rfcs/0280-fused-case.md) uses a private
four-byte ID, little-endian original u64 length and u32
CRC-32/ISO-HDLC, then complete RMG1. Double literal marker
bytes. Explicit (XE01) maps each ASCII capital to byte 1
and the lowercase spelling. Space (XS01) instead maps only
a space followed by a capital to byte 1 and the lowercase
letter. Dual (XD01) also maps remaining capitals to byte 2
and the lowercase letter. Undo after inverse sorting.
No marker saved total bytes.

[0281](../../docs/rfcs/0281-case-plane.md) adds a u32
lowercase RMG1 length before the inner stream. Follow it
with case bits coded by TAK's binary arithmetic coder.
Process ASCII letters only. One means uppercase. The
[component hashes](../../benchmarks/reports/raw/2026-12-21-case.tsv)
confirm identical lowercase bytes for all four methods.
The lowercase stream saved 12,580 bytes. Joint needed
21,960 case bytes plus 60 header bytes. The earlier case
errors therefore warrant separate analysis from BWT size.

For reproduction let h hold the previous four lowercase
bytes, latest byte low. Keep the low 32 bits of all hashes.
Let f and p be the low byte and low 16 bits of h. Let H
hold the last 32 case bits. Set c to the current lowercase
byte, n to the following lowercase byte or zero and F to one
at the start of an ASCII letter run and zero otherwise.
Let i be the zero-based position in that run, L its length,
W its lowercase polynomial hash (start at zero, multiply by
263 and add each byte), V the previous run's hash, and
K = W XOR (701 i). Initialize histories to zero. Use these
15 keys in order, with R denoting 32-bit rotate left.

    F, min(i,8), f, p, h mod 2^24, H mod 256,
    256(H mod 16)+f, 65536(H mod 4)+p,
    c+256F, 256c+n+65536F, K, K XOR R(f,13),
    K XOR R(V,7), 32 min(L,32)+min(i,31), K XOR ((H mod 8)<<24)

At one-based key j index the upper 21 bits of
(key XOR (j × 0x9e3779b9)) × 0x85ebca6b. Use one shared
zeroed table of byte pairs. Read all before updates. For
counts a,b use half the RFC 0157 stretch of
floor((4096a+2048)/(a+b+1)). Prepend bias 256. Select
initially zero logistic rows by 4F + (H mod 4). Use the
existing run_mix estimate and train with divisor 16384.
Increment observed counts to 255. Replace an opposite count
v above five with 5 + floor((v−5)/8). Past (CP01) sets
n,W,V,L to zero. Joint (CJ01) uses the complete spelling.

[0282](../../docs/rfcs/0282-case-state.md) computes separate
rows with keys 1–8 and 9–15. Keep the bias in both. All
pilots train all three rows. Use one state per F starting
at 32768. Combine the two partial estimates by RFC 0174
mix, structure first. Mps (CM01) applies H from RFC 0174.
It contracts a two-state distribution with the diagonal
outcome likelihoods, normalizes and applies a symmetric
switch. Grad (CG01) uses the matched gradient in
[section 4 of the previous report](2026-12-21-regime.md).
Mps beat grad by 64 bytes pooled, losing on two windows.
The single joint row beat both. No tensor promotion.

### Suffix order

[0283](../../docs/rfcs/0283-collation.md) uses the 16-byte
wrapper above. Word (JW01) reverses each maximal ASCII
letter run. For adj (JA01) sort bytes by lowercase byte
then original value. Freq (JF01) sorts by descending count
then byte. Near (JN01) starts with the most frequent symbol.
Append the remaining present byte whose predecessor vector
has the largest dot product with the last appended vector.
Coordinate a for symbol b is the square root of count(ab)
divided under the root by count(b). Break ties by descending
frequency then ascending byte. Append absent bytes in byte
order. Replace bytes by indices. Freq and near transmit all
256 inverse bytes. Floating point affects only encoder order.

[0284](../../docs/rfcs/0284-signed-sort.md) uses prefix
doubling. After the ordinary stable sort at width w reverse
each tied first-half group if an odd number of positions in
its first w bytes have the reversal flag. Normal, alt, white
and odd flag respectively no bytes, all bytes, ASCII whitespace
as in Rust is_ascii_whitespace, or odd values. Private magics
OR00 through OR03 replace RMG1 in that order. On inverse use
count−1−occurrence instead of zero-based occurrence for flagged
bytes in the LF mapping. Keep sentinel handling. Restoring
the standard ID on normal gave the same three artifact hashes.
Odd came within 61 bytes of the control but still grew.

### Dictionaries

[0285](../../docs/rfcs/0285-phrase-collapse.md) uses the
[DH01 layout](../../docs/rfcs/0287-bound-token-sort.md) for
trusted pilots, with separate IDs. Count whole maximal runs
of ASCII alphanumerics (tokens, DT01), all other ASCII bytes
as a class (sep, DS01) or both independently (allrun, DA01).
Keep lengths 2–48. Sort by the RFC 0287 gain and tie rule.
Pair with absent bytes in ascending order, discard nonpositive
gains and substitute exact runs. A zero-entry pilot still
pays 17 bytes. Punctuation lost. Tokens shrank all five
enwik9 files but grew Calgary by 7,706 bytes.

[0286](../../docs/rfcs/0286-dictionary-amortization.md)
low (DL01) and high (DH01) require at least 64 and 256
occurrences respectively. Fall back to RMG1 if empty.
The pilot filters after pairing. The high threshold won
development by 15 bytes over low. On checking w1 against
the [Rust implementation](../../benchmarks/runners/token_sort.rs)
we found that Rust fills vacant slots from lower-ranked
qualifying words. On full enwik9 three of the leading 50
words fail the threshold. [0288](../../docs/rfcs/0288-backfill.md)
records the difference. We repeated all 23 cases with Rust.
It uses the same decoder. The full trial uses the Rust rule.
An independent Python scan reproduced the 50 entries and
every byte of the 904,140,379-byte transformed input.

## 4. Reproduction

Base ee6cf31. Debian 13, Linux 6.18.64, AMD EPYC 9V74, two CPU
quota. Rust 1.85.0, Python 3.12.14. Screen each input under
a 1,000,000,000-byte address limit per process. Original pilot
wrappers used whole-file buffers on small trusted data only.
For each pilot use the substitutions above and encode and
decode with the matching build. Use [existing input hashes](../../benchmarks/reports/raw/2026-12-21-collation.tsv).
The Rust trial uses the following commands in benchmarks/runners.
Use new output paths. Substitute RMG1 for DH01 for the control.

```bash
rustc --edition 2024 -O -C target-cpu=native block_run_model.rs -o /tmp/model
rustc --edition 2024 -O compact_sort.rs -o /tmp/sort
python3 wide_runs.py encode . /tmp/model /tmp/sort "$input" "$artifact" DH01
python3 wide_runs.py decode . /tmp/model /tmp/sort "$artifact" "$restored" "$(stat -c%s "$input")"
cmp "$input" "$restored"
```

### Full enwik9, 21 December 2026

[Stage measurements and digests](../../benchmarks/reports/raw/2026-12-21-token-full.tsv).
The 356-byte DH01 header includes 50 entries. The remaining
161,424,916 bytes are RMG1 with primary index 284395011 and
inner CRC 687233395. Both checksums passed. The restored
billion bytes matched by cmp and SHA-256.

| Stage | Wall s | Child CPU s | Max child RSS KiB |
| --- | ---: | ---: | ---: |
| Sample, scan and substitute | 16.855 | 16.769 | 8448 |
| Global sort | 909.415 | 851.659 | 938020 |
| Encode pieces | 444.390 | 871.985 | 207264 |
| Decode pieces | 457.168 | 891.191 | 207236 |
| Inverse sort | 439.660 | 439.424 | 824848 |
| Expand and check | 7.165 | 6.903 | 8448 |

Stage sums are 1,370.660 and 903.993 seconds (127.0% and
148.0% child CPU). These are screening figures only. Wall
clocks are monotonic. CPU includes user and system time.
The inverse row differences cumulative CPU counters. RSS
uses the largest individual child high water mark, including
earlier children in the same controller. No simultaneous
group RSS measurement. Timings omit pauses, failed attempts,
separate inner CRC scans, external hashes and comparison.

For the artifact above set TAK_WIDE_WORKERS=2. The full
run used separate stage launches with intermediate files.
The timing build used the same Rust substitution with a
standalone entry point (4,035,672 bytes), compact_sort
(4,083,568), the existing RMG1 worker (4,262,784) and the
integrated Rust runner for expansion (4,673,352). Executables
and the Python driver are excluded for every size comparison.
For the staged run write the DH01 header followed by the
20-byte RMG1 header and process_pieces output. Read that
header back and reverse the stages. Use 125,000,000-byte
pieces except the final remainder. The commands above use
one integrated driver and include the CRC scans. Allow at
least 2 GB of temporary space in addition to input and output.

Use Linux RLIMIT_AS in bytes. Run the single sort alone
with 972,000,000 after 960,000,000 failed allocation.
The first controller at 28,000,000 ran out of memory before
coding during the CRC pass. No timing for that failure.
Use 40,000,000 for the controller and 480,000,000 for each
entropy worker or 960,000,000 for the single inverse.
Token processing used a 960,000,000 limit. Limit the sum
of concurrent codec process budgets to 1,000,000,000.
The integrated commands do not set these stage limits.
