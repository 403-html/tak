# Frozen literal run costs

RFC 0049 finds the lowest frozen-cost literal run ending at each
position in an RFC 0034 segment. Its sliding minima consider
every legal start at the existing length-bucket prices. The match
graph, forced decisions, and decoder stay fixed. All 84 streams
restored byte for byte.

| Corpus and profile | Complete bytes | Encode s | Decode s | Encode MB/s | Decode MB/s | Peak encoder KiB | Peak decoder KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Calgary RFC 0034 | 906,449 | 5.371 | 1.933 | 0.605 | 1.682 | 114,532 | 43,940 |
| Calgary RFC 0042 | 907,499 | 5.101 | 2.090 | 0.637 | 1.556 | 114,440 | 43,952 |
| Calgary RFC 0049 | 906,789 | 5.801 | 1.936 | 0.561 | 1.679 | 115,256 | 44,068 |
| Canterbury RFC 0034 | 590,818 | 3.787 | 1.348 | 0.607 | 1.704 | 106,728 | 38,432 |
| Canterbury RFC 0042 | 561,074 | 3.653 | 1.203 | 0.629 | 1.910 | 105,436 | 38,432 |
| Canterbury RFC 0049 | 573,234 | 3.725 | 1.466 | 0.617 | 1.568 | 107,412 | 38,560 |

Calgary saves 710 bytes against the RFC 0042 approximation and
grows by 340 against the RFC 0034 control. Canterbury saves
17,584 bytes against RFC 0034. Kennedy.xls alone contributes
17,930 bytes. Across the other nine Canterbury files, the
aggregate grows by 346 bytes. RFC 0042 was first run on
Canterbury for this comparison. It saves 29,903 bytes on
kennedy.xls and grows by 159 across the other nine files.

The exact segment solver minimizes its frozen estimate. Its
complete streams use adaptive distributions that change with the
parse. Minimizing the frozen estimate does not guarantee a
smaller adaptive artifact, as the Canterbury comparison shows. The observed gain
is concentrated on one file. Its interaction with byte shuffle
remains unmeasured.

The Calgary gate fails. The unwrapped candidate is 20,929 bytes
above xz -9 on Calgary. The retained byte-shuffle selection is
893,989 bytes, 8,129 above xz -9. The retained enwik9 stream is
243,396,020 bytes, 27,721,824 above xz -9 and 46,396,020 above
the nominal 197 MB M2 ceiling. The candidate stops before
transform selection and enwik9.

Times sum single per-file runs and include process startup and
output. Peak RSS is the largest per-file value. Exact comparison
follows timed decoding. The benchmark verifies input lengths and
hashes against RFC 0045, both corpus controls against RFC 0045,
and the Calgary approximation against RFC 0042.

## Reproduction

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
python3 benchmarks/runners/measure.py --timing enc.tsv --stdout enc.out \
  target/release/tak-lz-stream encode-variable-order-exact-runs INPUT ARTIFACT
python3 benchmarks/runners/measure.py --timing dec.tsv --stdout dec.out \
  target/release/tak-lz-stream decode-variable-order ARTIFACT RESTORED --max-output INPUT_BYTES
cmp INPUT RESTORED
```

Repeat with `encode-variable-order-repriced` and
`encode-variable-order-literal-run` as controls. Run each file
independently. Exclude Canterbury ptt5 after checking byte
identity with Calgary pic. Record full artifact size and digest.

Source is `a504124` plus RFC 0049. Linux 6.18.57, Intel Xeon
Platinum 8573C, x86-64, three visible logical CPUs, 10,207,480 KiB
visible RAM, and an 8 GiB cgroup limit. Rust 1.85.0 release build,
Python 3.12.14, one codec thread, and one run per file and profile.

- [Raw Calgary rows](../../benchmarks/reports/raw/2026-11-25-literal-run-minima-calgary.tsv)
- [Raw Canterbury rows](../../benchmarks/reports/raw/2026-11-25-literal-run-minima-canterbury.tsv)
