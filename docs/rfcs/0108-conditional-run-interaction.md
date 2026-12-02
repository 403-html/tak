# RFC 0108. Conditional tensor correction for sparse run contexts

The benefit of a return to the older BWT run may depend on the pair of
run bytes even at fixed previous rank and length. RFC 0107 modeled the
joint context density. Here a rank-four dot product predicts the binary
return directly. The front embeddings depend on previous rank and length,
and the older-byte embeddings share evidence across states. The older byte
distinguishes histories with the same adjacent byte. Shrink the correction
as the dense row gains observations. Compare complete artifacts against
the same dense estimator with additive byte effects alone, and against TBR4.
Use fixed integer updates and reset at block boundaries.

Screen all Calgary members, two 16 MiB enwik9 windows at 374931456 and
874971136, and Silesia dickens, nci and mozilla. Require exact restoration,
lower aggregate size than both controls on each group, and peak decoder
RSS below 1 GiB. If these pass, verify full enwik9 against both controls.

## Decoder

TBA8 and TBT8 use the TBR4 framing, arithmetic coder, and resource limits.
Use its initial move-to-front order, including for the first two runs.
Change only the first rank magnitude decision. Let f and o be the low six
bits of the current front and second symbols. Set s to four times the
previous rank logarithm capped at three plus the previous length logarithm
capped at three. Index the left factor and bias by i = 16f + s. Index
the right factor and bias by o. This is a tensor train with a fixed first
core selecting f and four latent components joining (f,s) to o.

Initialize both biases, the left factors, and all dense counts to zero.
For right component k from zero to three, multiply o+1 by 2654435761
modulo 2^32, rotate left by 7k bits, and use +64 for a set high bit
or -64 otherwise. Use signed division rounded toward zero.

1. For TBT8, divide the dot product of the two four-element vectors
   by 64 to obtain d. For TBA8 use d = 0.
2. Add d and both biases to the TBR4 frequency. Clamp the sum to
   [1,4095] to obtain q. In row (i,o) use zero and one counts a,b.
   Decode with zero frequency clamp((16q + 4096a)/(16+a+b),1,4095).
3. For a decoded zero use error e = 4096-q. For a one use e = -q.
   Add e/64 to the left bias and e/128 to the right bias. Clamp
   each bias to [-2048,2048].
4. In TBT8 add e times the old opposite component divided by 16384
   to each left component and by 32768 to each right component.
   Clamp each to [-256,256]. The largest absolute product before
   division is 4095 times 256 and fits signed 32-bit arithmetic.
5. Increment the observed count. When the row sum reaches 256, halve
   both counts with truncation. Update the TBR4 frequency with the
   decoded bit. Reset this state for each block.

## Decision

Close the fixed-weight model. It saved 1,728 bytes against the additive
control on the enwik9 windows and 4,621 on the Silesia screen but added
134 bytes on Calgary. RFC 0109 tests causal weighting of the same interaction.

[Measurements](../../research/experiments/2026-12-02-conditional-run-tensor.md)
