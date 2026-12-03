# RFC 0115. Condition persistence on context support

In RFC 0114, successive visits to a lane can alternate between familiar
and rare two-run contexts. The best prediction order may persist across
visits of similar support even when intervening visits favor a different
expert. Partition each three-state chain by the count already in the
hashed pair row. Use four support groups with boundaries 4, 16 and 64.
Keep the same emissions, transition, rank and block framing.

Compare TKH5 with TCX4, TCI4 and a classical adaptive mixture (TKA5)
using the same support groups. The latter smooths posterior responsibility
over past events to learn mixture coefficients. It starts at the same
weights. Require smaller complete pooled artifacts than all three
controls on Calgary, two enwik9 windows, both Silesia groups and Canterbury.
On a pass verify full enwik9 with the new profile and adaptive control,
with exact restoration and under 1 GiB decoder RSS.

## Decoder differences

Use RFC 0114 arithmetic and block reset. Before coding a bit, select
the lane bank from the pair row's current sum, after any halving on
the previous visit. Each bank has 64 RFC 0114 lanes. TKH5 uses the
same TCX4 posterior update within that bank. TKA5 computes the same
two prospective weights. For each, store floor((31 old + prospective
+ 16)/32). Derive the remaining weight by subtraction from 65536.
This control adapts to the same observations and has the same lane
partition and number of learned weights.

## Screen outcome

Close the partitioned chain. Relative to TCX4, TKH5 saved 55 bytes
on Calgary but added 3,502 bytes on the three Silesia screen files.
TKA5 beat TKH5 by 2,184 bytes on the two enwik9 windows. All 36
TKH5 artifacts passed byte comparison. Measure TKA5 on full enwik9
to compare the retained TCX4 candidate against adaptive coefficients.

[Per-input screen measurements](../../benchmarks/reports/raw/2026-12-03-context-order-chains-screen.tsv)

## Matched adaptive control

Measure TCA4 on full enwik9, the five screen groups and the fresh
Debian sample. TCA4 applies the TKA5 smoothing update to the original
64 TCX4 lanes. It has the same state size and context partition as
TCX4. This completes the two-by-two comparison of update rule and
support partition on the screened inputs. Keep the original acceptance
decision for TKH5.
