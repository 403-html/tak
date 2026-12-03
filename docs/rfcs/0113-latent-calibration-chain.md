# RFC 0113. Track persistent probability errors with a tensor train

Two BWT histories can have the same recent bytes and the same current
TLT2 probability but different sequences of earlier prediction errors.
Test whether the sign of those errors persists locally. Use a hidden
Markov model, equivalently a nonnegative bond-dimension-three tensor
train over successive binary outcomes in each probability bin. Each
observed bit multiplies the forward state by its diagonal likelihood
matrix and a non-diagonal transition matrix.

Use 32 zero-frequency bins each for rank and length. Use frequencies
p-d, p and p+d with d=floor(min(p,4096-p)/4). Start with state weights
1/4, 1/2, 1/4. After conditioning on each bit, retain 127/128 of the
posterior and mix 1/128 of the initial state back in. With independent
states at every step the identical three emissions give exactly p.
Compare with this TLT2 ablation and with a classical adaptive scalar
residual in the same bins. Give both candidates the same online choice
between their correction and p.

Require complete size below both controls on Calgary, two enwik9 windows
and three Silesia screen files from RFC 0112. Then test Silesia x-ray
and xml and full enwik9. Require exact restoration and under 1 GiB
peak decoder RSS. Stop at a failed screen.

## Decoder operations

Use the TLT2 framing, block limit and model. TCH3 enables the chain and
TCS3 enables the scalar control. Let Q=65536. Allocate 64 bins per
block. For a raw TLT2 zero frequency p, use floor(p/128), plus 32 for
length bits. Use all bits of the corresponding rank or length operation.
Reset each bin with L=H=16384, gate weight w=32768, and scalar bias b=0.

For TCH3 set M=Q-L-H. Its three emission frequencies are u=p-d, p,
and v=p+d. Compute q=floor((Lu+Mp+Hv+32768)/Q). This is forward
contraction of the three-state chain. For TCS3 use q=p+clamp(b,-d,d).
Both code at floor((wq+(Q-w)p+32768)/Q). Train the ordinary TLT2
predictor as if it had coded the observed bit at p.

For an observed zero define F(x)=x. For a one use F(x)=4096-x.
Set E=wF(q) and D=E+(Q-w)F(p). Replace w with
clamp(floor((QE+floor(D/2))/D),1,65535).

For TCH3 set A=LF(u), B=MF(p), C=HF(v), N=A+B+C, all from the old
weights. Replace L with 128+floor(65024A/N) and H with
128+floor(65024C/N). The middle weight absorbs rounding. The largest
products fit in unsigned 64-bit arithmetic. For TCS3 set target=4096
on a zero and target=0 on a one. Add (target-p-b)/32 to b, truncating
toward zero. At d=0 both models still update. All probabilities of both
outcomes stay positive.

For real-valued arithmetic the transition is 127I/128 plus a matrix
whose every row equals (1/4,1/2,1/4)/128. The observation matrices
are its product with a diagonal matrix of outcome likelihoods, in
observation-then-transition order for a row state vector. The integer
operations above specify the experimental decoder. Resetting the state
at each decision gives q=p and makes the gate ineffective. This gives
the TLT2 payload as the memoryless control.

The forward recursion follows the hidden Markov model formulation in
[Rabiner (1989)](https://doi.org/10.1109/5.18626). The matrix product
over an observed sequence is a tensor-train contraction in the sense of
[Oseledets (2011)](https://doi.org/10.1137/090752286). The measurements
test this fixed-point construction inside TAK.

## Short conformance vector

This complete TCH3 artifact restores the 32 ASCII bytes
ABACABADABACABAEABACABADABACABAF.

```text
54434833200000000000000020000000010000000d0000004e1495a2fb3f95d9824dee7903f8800852
```

The inverse BWT uses primary index one. An output limit of 31, a
truncated payload and an altered CRC were each tested and rejected.

## Decision

Retain TCH3 as an experimental research profile. All screened groups and full enwik9 passed the size, restoration and decoder memory gates. Full enwik9 saved 197,541 bytes over TLT2 and 150,775 bytes over TCS3.

[Report and raw results](../../research/experiments/2026-12-03-latent-calibration-chain.md)
