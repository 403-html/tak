# RFC 0158. Infer spacing for packed binary data

Test whether causal bit neighborhoods across three earlier rows improve on RFC 0054's column reordering. Estimate spacing from XOR distance without filenames. Freeze the search at 8 through 512 bytes. Require smaller complete artifacts than RFC 0054 on Calgary pic and both independent libtiff rasters. Charge all 18 Calgary trials, keep the smaller verified artifact per file and disclose single-profile sizes. No text claim. Reject invalid spacing, excess output and any failed byte comparison.

RBC1 uses RFC 0156 framing, checksums and limits. Skip BWT, store primary index 1 and prefix each coded block with a two-byte little-endian stride. Process bytes MSB first. Reset state per block. Unavailable history is zero. Use the existing binary arithmetic coder.

## Context definitions

The encoder minimizes summed differing bits at byte offsets from 512 to the end, stepping by max(1,floor(block length/8192)). Break ties toward shorter spacing. Decoder behavior depends only on the stored value. For each bit take seven-bit windows x,y,z centered at that position one, two and three strides earlier. Use linear bit offsets with the earliest bit most significant. Let A,B be their respective two-bit fields ending at the center for x and y. Let Hn be the n most recent bits, newest least significant. Let Xn, Yn and Zn be centered n-bit fields. Brackets mean bit concatenation with the first field most significant.

Use RFC 0157 prediction with original frequency 2048 and these ten keys in order.

    H4, center(x), [H2 X3], [H3 X5], [H2 X3 Y3],
    [H3 X5 Y5], [H5 x], [x y], [H2 X3 Y3 Z3], [A B H2]

Set tag to 256 times the two-bit field starting at the center of x plus H1. Use the same weight rows, count updates and rounding as RFC 0157.

## Decision

The inferred spacing reduced all three raster artifacts. Retain for research. [Measurements and limitations](../../research/experiments/2026-12-12-run-mixture.md)
