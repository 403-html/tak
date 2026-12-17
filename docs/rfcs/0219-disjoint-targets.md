# RFC 0219. Disjoint target windows

Reserve five bytes at every eligible opcode, even when the high byte
prevents conversion. All marker and high-byte decisions now read
unchanged bytes. Repeat the two 0218 arms and gates. A forced MS12
control separates the effect of the transform from selection.

Also test the same winner above the MIX12 cutoff through 8 MiB.
Use Python 3.13 as a large executable and reserve libcrypto.so.3
as an independent shared object. Reset the position and model every
4 MiB. Require both files to beat MIX12, MS12, xz and method 5 before
extending the cutoff. Compare complete artifacts under 0218 rules.

## Selection and decoder

The E8-only arm won on both development inputs. Freeze that rule.
The EX12 encoder reads at most 20 bytes to test eligibility. The
length must be 20 through 8,388,608 bytes inclusive. Bytes 0 through
5 must equal `7f 45 4c 46 02 01` and bytes 18 and 19 must equal
`3e 00`. This is a selector hint, not an ELF validator. Delegate
everything else to MIX12. Never execute the input.

CT12 is private to the research runner. Inherit the entire
[MS12 envelope and decoding procedure](0217-record-identifiers.md)
except for the four-byte ASCII magic CT12 and the following inverse
between MS12 decoding and the CRC check. The checksum covers the
original bytes. Reset i to zero on every block. Read and write
three-byte unsigned integers least significant byte first.

```text
i = 0
while i + 5 <= block_length:
    if block[i] != 0xe8:
        i = i + 1
        continue
    if block[i+4] in {0, 255}:
        v = read24(block, i+1)
        write24(block, i+1, (v - (i+5)) modulo 16777216)
    i = i + 5
```

Encoding uses addition instead of subtraction, before MS12 prediction.
Every step leaves its deciding bytes untouched. It also leaves all
future windows untouched. By induction the two scans choose identical
positions, including false positives, overlapping markers, and incomplete
tails. Modular subtraction restores the original operand. The transform
uses constant auxiliary space and needs no per-call metadata. No
published method or TAK-C identifier changes.

Example at offset zero, `e8 ff ff ff ff` becomes `e8 04 00 00 ff`.
A following E8 at offset five adds ten. Test all high bytes, the
0218 counterexample, truncated inputs, output caps and checksum failure.

## Decision

Retain E8-only CT12 under opt-in EX12. The two large inputs beat both
external baselines and forced MS12. The smaller development and transfer
totals also beat both external baselines. No output grew over MIX12.
The additional x86-filtered xz comparison is a separate control.
[Measurements and limitations](../../research/experiments/2026-12-17-targets.md).
