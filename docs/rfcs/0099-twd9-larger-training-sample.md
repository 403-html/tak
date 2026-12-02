# RFC 0099: Sample more input for the 64-bank dictionary

- Status: Rejected at the pooled size and transfer gates
- Date: 2026-12-02
- Scope: Maximum-compression encoder research
- Format change: None

The 64-bank dictionary admits 16,480 entries. A 16 MiB training
sample can miss repeated words that occur in a small part of a
long input. Test a 64 MiB distributed sample with the same word
scores, palette rules, bank count, stream format and TK32 encoder.
The existing decoder reads the resulting artifacts.

Use the two 64 MiB enwik9 windows and Silesia transfer input from
RFC 0097. Use its 64-bank streams as the control. Require exact
restoration and under 1 GiB peak process RSS for all trials.
Charge the entire artifact. Advance the larger sample only if
it saves at least 0.5% pooled on enwik9 and saves bytes on the
transfer input. These windows fit entirely in the larger training
budget. Treat their results as screening and require full enwik9
verification before selecting the candidate.

## Screening result

The larger sample saves 58,520 bytes (0.182%) across the two
enwik9 windows. The Silesia artifact grows by 3,713 bytes.
All candidate files restore exactly within the memory cap.
Keep the 16 MiB training budget.

[Experiment report](../../research/experiments/2026-12-02-twd9-larger-training-sample.md)
