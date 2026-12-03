# RFC 0114. Switch rank and length context experts with a tensor train

In sorted runs, two histories with the same front byte and prefix can
favor different context orders. The older distinct run byte changes the
pair estimate, and past prediction successes can indicate whether that
estimate is currently reliable. Test a rank-three hidden Markov chain
whose emissions come from different context orders. RFC 0113 used
fixed offsets around one estimate. This experiment uses content-dependent
emissions and transfers state across visits to the same decision family.

Compare identical emissions with the state reset before every observation
(TCI4), posterior state carried through a mixing transition (TCX4), and
retained TCH3. Use complete artifacts for Calgary, two RFC 0113 enwik9
windows and the three Silesia screen files. Require smaller pooled size
than both controls, exact restoration, and peak decoder RSS below 1 GiB.
Then validate on x-ray, xml, Canterbury and full enwik9.

## Decoder

Use TLT2 framing, block limits, and raw zero-frequency predictor p.
Set tag to the unary level for rank magnitude, 256 plus the low byte of
the binary prefix for rank residuals, 512 plus the unary level for length
magnitude, or 768 plus the low byte of the binary prefix for length
residuals. Both prefixes include the leading one. For rank decisions use
the first two move-to-front bytes before the move. For length decisions
use the first two after the move. These bytes are f and o.

Allocate zeroed pairs of zero/one counts. Index the short table by
256 tag + f. Index the pair table by the high 20 bits of
((256 tag + f)256 + o) times 2654435761 modulo 2^32. Collisions share
counts. For counts (a,b) and prior x, define P as floor((4096a+16x)/
(a+b+16)), clamped to [1,4095]. The three emissions are p, s=P(short,p)
and t=P(pair,s). After observing each bit, increment its entry in both
rows. When the sum reaches 192, halve both entries, rounding down.
Update the raw TLT2 predictor with the observed bit as usual.

Use 64 lanes. Index by 16 floor(tag/256)+floor(p/256). The short and
pair weights S and T start at 16384 each, with B=65536-S-T. Code at
floor((Bp+Ss+Tt+32768)/65536). For a zero let F(x)=x and for a one
let F(x)=4096-x. Set A=S F(s), C=T F(t), N=B F(p)+A+C from the old
weights. In TCX4 replace S with 64+floor(65280A/N), and T with
64+floor(65280C/N). TCI4 retains its initial mixture. All divisions
above are unsigned, with 64-bit intermediates. Each block resets the
counts and weights. All outcomes retain positive frequency.

For each lane the real-valued chain alternates a diagonal observation
matrix with a transition that retains 255/256 of the posterior and
mixes in 1/256 of the initial distribution. The context counts determine
the diagonal entries causally. The tensor-train contraction propagates
three weights across the resulting sequence. Integer rounding is defined
above. The memoryless control uses the same counts, priors and emissions.

## Decision

Retain TCX4. All five groups and full enwik9 passed the size, restoration and decoder memory gates.

[Measured results and raw records](../../research/experiments/2026-12-03-context-order-chains.md)
