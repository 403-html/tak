# RFC 0163. Direct bit prediction for small inputs

A small file provides few matching suffixes after block sorting. Direct prediction can instead use matching byte prefixes, recent words and long copies. Test integer logistic mixing of byte-prefix experts with the existing range coder. Retain the raster selector and leave the large-file path unchanged. Compare against AUTO3 on 18 independent Calgary members. Record cases where direct coding loses. Test transfer on the RFC 0160 panel and reserve /usr/bin/size, /usr/share/common-licenses/Apache-2.0 and /usr/share/gdal/gdalicon.png if present for final evaluation. Require exact restoration, bounded allocations, complete sizes including framing and less than 1 GiB per process. Require improvement on Calgary before pursuing refinement. Do not extrapolate speed to large files.

## 1. Dispatch and framing

AUTO4 is an encoder option. Apply the RFC 0160 raster selection first. Otherwise use PFX1 at up to 1,048,576 bytes inclusive. Above this threshold retain RFC 0162 AUTO3. No filename or trial encoding enters the decision.

PFX1 uses the RFC 0159 stream layout. All fields are little-endian. The header has ASCII PFX1 at offset 0 and an eight-byte uncompressed size at offset 4. Reject totals above 4294967295 or the caller limit. Until that size is exhausted, read four unsigned 32-bit fields at block offsets 0, 4, 8 and 12. Require length equal to the lesser of remaining bytes and 1048576, marker one and coded length in 1 through twice length plus eight. The fourth field is CRC-32/ISO-HDLC of the uncompressed block. Decode the coded length bytes starting at offset 16 directly without sorting. Verify the checksum before emitting that block. Reject truncation, invalid fields, excess output and trailing stream bytes. An empty file ends after its header.

## 2. State and byte contexts

Reset all state at each block. Process bytes in order, bits most significant first. Use unsigned 32-bit wrapping arithmetic for hashes, shift histories and rotations. All numbers below are decimal unless prefixed with 0x. Initialize histories and tables to zero. At each byte position p starting with zero, h holds the last four bytes, newest in the low eight bits. Use zero for missing bytes. Let f and pair be the low eight and sixteen bits of h. Starting with h, multiply by 317 and add the byte i positions back for i from 5 through 16. Let e(i) denote each resulting state.

Append a four-bit class to c after each byte. Assign 1 to ASCII lowercase, 2 to uppercase, 3 to digits, 4 to space, 5 to LF, 6 to NUL, 7 to bytes above 127 and 8 otherwise. For ASCII letters update w to 263w plus the lowercase byte. For other bytes when w is nonzero, assign (v,u,w) = (u,w,0). R means rotate left, AND masks bits, and XOR is bitwise exclusive OR.

Use the following ordered keys.

    0, f, pair, h AND 0xffffff, h, e(5), e(6), e(9), e(16),
    (h >> 8) AND 255, h AND 0xff00ff, h AND 0xff0000ff,
    c AND 65535, c, w, w XOR R(u,11), u XOR f, w XOR R(v,9),
    h AND 0xe0e0e0e0, (c AND 0xffffff) XOR pair

Define H(x) by the following steps.

    x = (x XOR (x >> 16)) * 0x7feb352d
    x = (x XOR (x >> 15)) * 0x846ca68b
    return x XOR (x >> 16)

## 3. Match and count state

Use a table of 524288 positions indexed by the low 19 bits of H(h). If match length is zero, take the previous position at that index as source. Count equal bytes backwards from immediately before both positions, stopping on mismatch, after 64 bytes or before position zero. Always store p at this index. A length of at least four activates the source byte. Deactivate after any mismatching bit. If still active after the byte, increment source and length. Otherwise set length to zero.

Allocate the smallest power of two covering eight times the uncompressed block length, clamped to 2^15 through 2^22 slots. Each slot contains a 16-bit tag and 15 pairs of byte counts. Start prefix P at one per byte. For shifts s from 7 to 0, perform lookups at s=7 and s=3. For each key k in order with zero-based index i, compute x=H((263k+P) XOR ((i+1) times 0x9e3779b9)). The tag is the low 16 bits of (R(x,2) XOR (x >> 16)) OR 1. Starting with j equal to x modulo table length, scan j, j XOR 1, j XOR 2, j XOR 3. Use the first matching tag or empty slot. If none, replace the first slot minimizing the sum of count pair zero. Clear counts on replacement and set the tag. Retain the indices through the nibble even on collisions.

Let t=2^(3−(s mod 4)). Read count pair t−1+(P mod t) in each slot after all lookups. After decoding the bit increment its count up to 255. Replace an opposite count above five with three plus half that count rounded down. Update slots in key order. Append the bit to P by doubling and adding it.

## 4. Frequency and updates

Use RFC 0157 integer log odds S and inverse. Form a vector of 43 signed values. Start with 256. For each count pair (a,b) append S(floor((4096a+2048)/(a+b+1))) and a purity indicator. This indicator is 256 if only a is positive, −256 if only b is positive and zero otherwise. For an active match append 256 times sign and 256 times sign times min(12,floor(log2(length))). Sign is one for a predicted zero and minus one for a predicted one. For no match append two zeros.

Let d be the largest i+1 among nonempty pairs for i below nine, or zero. Select four rows from 1024 initially zero weight vectors.

    P, 256+f, 512+16d+s+8[active], 768+(c AND 255)

Sum all four dot products in signed 64 bits. Divide by 65536 rounding down and clamp to ±3072. Invert per RFC 0157 to obtain zero frequency q. Decode the next bit with the existing 32-bit binary arithmetic coder. Apply the RFC 0157 weight update independently to all four rows with the same error and vector. Each component has magnitude at most 3072 and each weight at most 262144. The summed products fit signed 64 bits and error times component fits signed 32 bits.

The reference encoder produced payload 54411a64ac46148073b928211fa6f36eb763d0 for the 19 bytes of ASCII “TAK mix. TAK mix.” followed by 00 ff in hexadecimal. This is a decoder regression vector.

## Decision

Retain AUTO4 for research. It passed M2c with exact restoration on both corpora. [Measurements](../../research/experiments/2026-12-12-prefix-experts.md)
