# RFC 0345. Couple rank and length through a latent regime

A long sequence of alternations between two symbols may coincide
with fewer singleton runs. A byte bigram cannot track the duration
of that regime or evidence received from intervening lengths.

Start with unflagged RFC 0343. At tags 0 and 512 introduce one
half-stretched forecast as an additional input. Share a two-state
row initialized at equal mass. State A emits zero at frequency
3072/4096 on rank and 1024/4096 on length. B reverses these.
Predict with the RFC 0174 rounded mixture. Only after coding
multiply by the diagonal observed emission and apply a symmetric
transition with switch probability 1/32. If L and R are the prior
Q16 masses times the respective observed frequencies, the new
first mass is 2048 plus floor(61440 L / (L+R)). The learned
coefficient can discount or reverse the proposed correlation.

Compare the same emissions, evidence and input with a classical
gradient update as in RFC 0332. Repeat each with separate states
for rank and length to isolate coupling. All products fit u64.
Use RFC 0335 gates. Require the shared tensor to beat both shared
gradient and separate tensor before crediting coupling. No higher
rank, side information or decoder change outside this probe.

## Decision

Reject the coupled model. Its total exceeded the matched
gradient by 13 bytes and separate posterior by 14 bytes.
See the [measurements](../../research/experiments/2026-12-29-run-context.md).
