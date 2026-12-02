# RFC 0107: Adapt a block-local tensor on BWT runs

- Status: Closed (predictive gate failed)
- Date: 2026-12-02
- Scope: Predictive diagnostic
- Format change: None

RFC 0105 measured a two-run dependency. Its static tensor and
the smaller RFC 0106 correction failed the Calgary or Silesia
gate. Test whether local adaptation can capture the dependency
without transferring fitted parameters. The prior run byte
can change the probability of a return at rank one when the
current front byte and previous rank and length state agree.
An adjacent-byte bigram cannot distinguish these histories.

Use the RFC 0105 first rank-bit events. Fit a rank-four
nonnegative product tensor online. Each latent component has
categorical counts for the front byte, older byte, state and
outcome. Contract the first three factors and the mixture
weight, then predict the outcome through the last factor.
The product representation is a tensor train with diagonal
interior cores. Update every component with its posterior
share of the observed event. The predictor uses only earlier
events in the block and starts from fixed priors.

Compare with unmodified TBR4, classical short and dense
adaptive count tables, and an otherwise identical tensor
that omits the older-byte factor. All four alternatives
mix their predicted zero frequency with TBR4 at weight 1/8.
Their parameters start from fixed priors and have zero
transmitted-byte cost in this diagnostic. Use integer
frequencies and clamp the mixed zero frequency to 1–4095.

Each context factor has eight prior counts per category and
24 extra counts when the category index modulo four equals
the component index. The outcome factor has eight prior
counts per outcome. The mixture weight is the component's
observed credit plus 256. Use Q20 factor frequencies and
round toward zero. Assign 256 credits per event with
cumulative integer rounding in component order. Halve the
observed counts after each 4,096 events. The ablation uses
a constant older-byte factor of one.

The short count table conditions on front byte and state
with one prior count per outcome. The dense table adds the
older byte and uses a prior equivalent to 16 events at the
short table's probability. Halve the counts in a row each
time its sum reaches 256.

Use two fresh 16 MiB enwik9 windows at 374,931,456 and
874,971,136. Evaluate each of the 18 Calgary files and Silesia
Dickens, NCI and Mozilla independently. Reset the model on
each input. Advance only if the full tensor beats every
control by 0.0005 first-bit loss bits per input byte in each
pooled corpus. Record scorer time and peak process RSS for
both the full pipeline and isolated scoring. This experiment
measures predictive loss. A passing result requires a
separate complete artifact and round-trip experiment.

## Decision

The older-byte factor improved on the short tensor on
all 23 inputs. The dense classical control had the lowest
pooled loss on each corpus. Close the experiment at the
predictive gate.

[Experiment and raw results](../../research/experiments/2026-12-02-block-local-bwt-tensor.md)
