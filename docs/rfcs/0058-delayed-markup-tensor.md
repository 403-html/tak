# RFC 0058: Test a delayed markup dependency

- Status: Rejected at tensor representation gate
- Date: 2026-11-30
- Scope: Predictive diagnostic
- Format change: None

## 1. Hypothesis

The most recent angle bracket strictly before the previous eight
bytes may predict the next byte's class even when nearby classes
are identical. For example, the same recent letters can occur in
a long opening tag and in element text. The older bracket state
distinguishes these cases. An adjacent-byte bigram, including the
factorization in RFC 0001, cannot condition on that state.

Test whether a rank-two nonnegative product decomposition of
the joint count tensor shares these dependencies better than
direct classical estimates. This is a coarse byte-class diagnostic.
It does not measure a complete compressed stream or the incremental
gain over TK32's trained literal probabilities.

## 2. Frozen experiment

Map each byte to one of four classes. Use whitespace (ASCII 9–13
and 32), ASCII letters and digits, XML delimiters and punctuation
(`<>=/"&;'`), and all other bytes. Exclude the first nine bytes of
each input. Use four features in this order: the last bracket
strictly before the previous eight bytes (none, opening, closing)
and the classes four, two, and one byte before the target.
Reset context at every window boundary.

Train on enwik9 bytes 0 through 1,048,575. Use the other three
1 MiB windows from RFC 0038 and the first 1 MiB of Silesia xml
as frozen evaluation inputs. All methods use the same training
bytes and target classes. Compare an exact-byte bigram, a
three-lag class estimate, and its full joint extension with the
delayed state. Smooth the bigram with half a count per class.
Smooth the three-lag rows with eight counts from their
previous-class distribution. Smooth full joint rows with 16
counts from their three-lag rows.

Fit the rank-two joint decomposition with 100 full-batch EM
iterations. Start with equal mixture weights and row-normalized
uniform draws from 0.5 to 1.5 using NumPy default_rng(58). Add half a count to
each mixture and categorical update. Quantize every joint
factor and weight using nearest-even rounding after multiplying by
255, then clamp to 1–255. To score a conditional,
multiply the weight and the five selected factor bytes in
each rank, sum ranks, and normalize the four outcome scores.
Products are at most 255^6 and their sum fits in u64.
Charge all 40 factor bytes before the tensor can advance.

The delayed-state joint classical model must improve on its
three-lag control in aggregate on enwik9 and on Silesia.
The quantized tensor must also beat the lowest-loss classical
control by at least 0.001 bits per input byte after the factor
charge in each corpus. Charge the tensor once per corpus
and give the classical models their training parameters for free.
Record full-precision and quantized diagnostics and stop before
artifact work if either gate fails.

## 3. Result

Delayed markup state improves on the same three-lag model by
55,201.200 diagnostic bits on the three enwik9 windows and
26,500.751 bits on Silesia xml. The exact-byte bigram remains
the strongest enwik9 control. The rank-two tensor loses to the
best classical control on both corpora before quantization and
parameter cost. Stop at the diagnostic.

[Experiment report](../../research/experiments/2026-11-30-delayed-markup-tensor.md)
