# Word substitution around TK32

## Fixed-transform screen

[RFC 0078](../../docs/rfcs/0078-tk32-word-substitution-screen.md)
uses a per-input dictionary of ASCII words. Preserve
word case and delimiters. Select up to 255 words from
the first 8 MiB. The two development windows and reymont
are no larger than the training limit. Use three trial
inputs with one run per arm. These are screening timings.

| Input | Arm | Complete bytes | Dictionary header bytes | Prepare s / peak KiB | Encode s / peak KiB | Decode + compare s / peak KiB |
|---|---|---:|---:|---:|---:|---:|
| enwik9-124999680 | control | 2,358,044 | 0 | 0.000 / 0 | 12.040 / 138,156 | 3.713 / 41,940 |
| enwik9-124999680 | words | 2,312,619 | 2,023 | 0.981 / 24,620 | 9.167 / 139,396 | 2.586 / 42,220 |
| enwik9-624951296 | control | 2,214,419 | 0 | 0.000 / 0 | 12.596 / 137,472 | 2.170 / 41,696 |
| enwik9-624951296 | words | 2,167,746 | 2,028 | 0.917 / 23,592 | 8.476 / 138,400 | 2.287 / 41,664 |
| reymont | control | 1,335,740 | 0 | 0.000 / 0 | 13.361 / 158,200 | 1.479 / 51,672 |
| reymont | words | 1,335,914 | 1,550 | 0.638 / 13,860 | 13.940 / 157,224 | 1.793 / 51,816 |

The candidate saves 45,425 and 46,673 bytes on the
development windows and adds 174 bytes on reymont.
All six decodes restore exactly. The fixed transform
fails the held-out size gate.

The prototype header contains four magic bytes TWD1,
an eight-byte original length, and a one-byte word
count. The same length-prefixed words and two-byte
codes as TWD2 follow. The screened pipeline hashes the
header followed by the full TK32 stream and counts both.
It keeps the metadata and payload in separate files while
decoding. The TWD2 follow-up writes one physical artifact
with an additional four-byte original CRC.

- [Raw prototype trials](../../benchmarks/reports/raw/2026-11-30-tk32-word-substitution-screen.tsv)

## Selection by complete size

[RFC 0079](../../docs/rfcs/0079-tk32-word-dictionary-selection.md)
charges the original CRC, length, dictionary, magic,
and every inner stream byte. Compare complete files and
choose smaller. Plain wins on a tie. This maximum-compression
research procedure pays for all candidates when starting
without a known plain artifact. The codec performs one
wide-chain search per candidate. Dictionary preparation
and wrapper assembly have separate timers.

Use commit `f06c3f8`, the release `tak-lz-stream` binary,
and the Python reference wrapper.

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
python3 benchmarks/runners/word_dictionary.py prepare INPUT TRANSFORMED HEADER
target/release/tak-lz-stream encode-variable-order-wide-chain TRANSFORMED INNER
cat HEADER INNER > ARTIFACT
python3 benchmarks/runners/word_dictionary.py decode target/release/tak-lz-stream ARTIFACT --max-output INPUT_BYTES | cmp -- INPUT -
python3 benchmarks/runners/word_dictionary.py select PLAIN ARTIFACT
```

Encode the untransformed input with the same TK32 command
to obtain the plain control. For enwik9, reuse the complete,
verified [RFC 0055 artifact](2026-11-30-wider-tk32-match-chain.md).
The digest of the original enwik9 input matches the
[external comparison](2026-11-22-enwik9-screen.md).

The host used Linux 6.18.57, an Intel Xeon Platinum 8573C
(x86-64), three visible logical CPUs, two CPUs of quota,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
The codec uses one thread. The build used Rust 1.85.0
and the wrapper used Python 3.12.14. The prototype and
full TAK run use CPU 1. The additional transfer trials
and the Zstandard recheck use CPU 0. They overlap the
full TAK run. Local integrity and workspace checks also
overlap part of the two full encodes. Encode and decode
timings are single samples.

## Transfer checks

| Input | Plain bytes | Wrapped bytes | Selected | Wrapped prepare s / peak KiB | Wrapped encode s / peak KiB | Wrapped decode + compare s / peak KiB |
|---|---:|---:|---|---:|---:|---:|
| reymont | 1,335,740 | 1,335,918 | Plain | 0.824 / 15,976 | 17.544 / 157,188 | 2.239 / 51,948 |
| dickens | 2,792,993 | 2,720,777 | Wrapped | 1.395 / 20,796 | 15.172 / 132,420 | 4.545 / 39,364 |

The held-out dickens wrapper saves 72,216 bytes (2.586%).
Reymont uses its existing exact stream. The wrapper also
restores reymont exactly, with 178 extra bytes. Selection
compares sizes with the complete metadata included.

The wrapper rejected a one-byte-short output limit and a
flipped bit in the original CRC on the physical dickens
artifact. Unit tests also cover truncated headers, invalid
tokens, a marker across the read boundary, and size ties.

- [Raw wrapper trials](../../benchmarks/reports/raw/2026-11-30-tk32-word-dictionary-transfer.tsv)
- [Raw dickens control](../../benchmarks/reports/raw/2026-11-30-tk32-word-dictionary-dickens-control.tsv)
