# RFC 0362. Exact tags for the persistent copy predictor

Can we keep every Dp78 decision with about half the suffix storage?
Keep the existing slot selection and collision replacement. For depths
three and four store the low 16 bits of the same 32-bit product.
The slot supplies the other half. Odd multiplication permutes u32.

At depth five test the low 26 bits of the original key. A distinct
40-bit key with the same tag differs by i times 2^26 for some
positive i below 2^14, after ordering the pair. Two products in one
slot must differ by less than 2^48 in absolute value. Thus their
modular difference has high word 0 or 65535. Require an exhaustive
check excluding both for every such i with the frozen multiplier.
Pack the count above the tag and retain eight successor bytes and
one singleton mask. Compare 13-byte and naturally aligned 16-byte
entries against the 24-byte reference. Restrict to plain Dp78.

Repeat RFC 0361 panels and limits. Reject on any stream difference,
restoration failure or failed proof. Require at least 1 MiB lower
development decoder peak and at most 10% median decode penalty on
five repeated development passes for a retained implementation.
Do not change the format or promote a new size record.

Decision. Retain dense for research. It passed both gates and
saved more memory than aligned. See the [repeated measurements](../../research/experiments/2026-12-29-budget.md#4-repeated-decoding).
