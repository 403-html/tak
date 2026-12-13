# RFC 0165. Reuse integer prefix arithmetic

## 1. Hypothesis and controls

The four PFX1 weight rows use the same features and error. Sum weights
before widening and compute each gradient once. Compare to e2e748f on
Calgary. Try a second representation with packed count states if exact
transitions fit 12 bits. Retain a change if it saves 10% median decode
time or 15% peak RSS without regressing either by over 5%. Screen once,
then run a warm-up and at least five paired rounds for the selected build.
Reserve strings, GPL-2 and DejaVuSansMono.ttf for transfer.

## 2. Compatibility and safety

Require identical complete artifacts for every input and compare every
decoded byte. Keep all PFX1 limits and the 1 GiB process cap. No search.
The large-file path stays unchanged. Reducing the number of hash slots
would change replacement and require a new format. Exclude that approach.

## 3. Exact representation

Enumerate both transitions from every reachable count pair starting
at (0, 0). Breadth-first traversal stops after 3,988 pairs. Each ID
indexes two successor IDs, the replacement cost, log odds and purity.
The zero state has zero features. Keep the 16-bit tag and store each
of 15 IDs in one byte plus one shared nibble. A tree takes 25 bytes
instead of 32. A full table takes 100 MiB instead of 128 MiB.
Use 32-bit copy positions because a PFX1 block holds at most 2^20 bytes.

Keep sequential updates even when several contexts select one slot.
Four weights sum to at most 2^20 in magnitude. The absolute feature
bound is 3,072. Multiply in i64 and accumulate at most 43 products.
The gradient numerator fits i32 since its magnitude is at most
4,096 times 3,072. Truncate once and clamp each updated weight as before.

## 4. Validation

Check both outgoing edges for every reachable pair against direct
arithmetic. Exercise all 4,096 packed values at each position with
neighbors set. Replay the published payload and the collision test.
Run a warm-up on each of two CPUs and three measured pairs per CPU
to balance the order. Pool the six measured pairs.

## 5. Decision

Retain the packed implementation for research. Median decode and
comparison time fell 19.1% and peak decoder RSS fell 22.3%. Every
Calgary artifact matched the previous AUTO4 digest. The large-file
model remains unchanged. [Evidence](../../research/experiments/2026-12-13-prefix-state.md)
