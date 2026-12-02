# RFC 0105: Test a tensor train on two preceding BWT runs

- Status: Rejected at the Calgary parameter-cost gate
- Date: 2026-12-02
- Scope: Predictive diagnostic
- Format change: None

For the first rank bit in TBR4, distinguish rank one from a
larger rank. When a byte returns after one intervening run,
it is second in the move-to-front list. The identity of that
older byte can change the probability of a return even with
the same front byte and previous rank and length categories.
An adjacent-byte bigram cannot distinguish these two histories.
Test whether a compact tensor train models the additional
dependency on unseen data.

Use the low six bits of each of the two previous run bytes.
Combine the preceding rank magnitude and length magnitude,
clamped separately to three, into a 16-value state. Take the
exact TBR4 adaptive zero probability before the first rank
bit. Exclude the first two runs of every block from scoring.
Use the same data and events in all arms.

Train on the first 32 MiB of enwik9. Test on 16 MiB starting
at offsets 124,999,680 and 624,951,296 and on the 18 Calgary
files independently. Apply the RFC 0104 BWT to each input.
Use a half-count binary prior for the short table. Smooth
the full table with 32 examples drawn from the corresponding
short row. Factor the full table minus the short table into
a tensor train with internal ranks four and four using two
successive truncated SVDs. Charge both the short table and
all three quantized cores for the tensor arm.

Use Q12 for lookup probabilities, Q11 for the first two
cores, and Q8 for the last core. Round to nearest even.
Clip the final probability to 1 through 4095. Contract with
signed 64-bit arithmetic and divide the signed result by
262,144 with truncation toward zero. Blend equally with
the TBR4 probability using integer division. Apply the same
blend to the short and dense classical tables. Give the
classical tables their parameters for free in the gate.

Advance to artifact work only if the quantized tensor beats
both unmodified TBR4 and the short classical arm by at least
0.0005 bits per input byte after charging the model on each
evaluation corpus. Report the dense classical diagnostic
as an additional comparison. This stage measures first-bit
predictive loss. It creates no compressed artifact.

## Result

The second run byte improves prediction in the dense classical
table on both corpora. The quantized tensor train saves 34,416
first-bit loss bits after charging the model on the pooled
enwik9 windows. On Calgary the model charge leaves 28,561
more bits than TBR4. The tensor also trails the free dense
reference before parameter accounting. Keep TBR4.

[Experiment report](../../research/experiments/2026-12-02-bwt-two-run-tensor-train.md)
