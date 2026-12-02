# RFC 0106: Code a compact tensor correction to TBR4

- Status: Rejected at the net predictive loss gate
- Date: 2026-12-02
- Scope: Predictive diagnostic
- Format change: None

RFC 0105 confirms a two-run dependency and measures a net
Calgary loss after parameter accounting. Test the same rank-four
tensor train without the static short table. Add half of the
contracted residual to the adaptive probability. Removing the
table reduces side information and keeps TBR4's adaptation.

Fit the same tensor with the same training extent as RFC 0105.
Multiply the first two cores by 127 and the last core by 16.
Round to nearest even and clamp each core entry to signed
values from −127 through 127. Charge all 1,344 bytes once per
corpus. The signed Q12 correction is the integer contraction
times 4,096 divided by 516,128, truncated toward zero. Add it
to the exact TBR4 zero probability and clamp to 1 through 4,095.

Use fresh 16 MiB enwik9 windows at 249,954,304 and 749,993,984.
Recheck all 18 Calgary files and use Silesia Reymont, Samba and
XML as additional transfer inputs. Keep the RFC 0105 shorter
classical arm. Also evaluate the dense residual with the same
adaptive baseline, blend strength and free parameters.

Advance only if the tensor beats unmodified TBR4 and the short
classical arm by 0.0005 first-bit loss bits per input byte after
the charge in each corpus. Dense residual loss is diagnostic.
The model must pass these checks before any artifact work.

## Result

The compact correction saves 10,349 bits before its parameter
charge on fresh enwik9 windows. After that charge it adds
403 bits. It adds 10,210 charged bits on Calgary and 69,407
on Silesia. The static residual fails transfer and the
candidate stops before an artifact trial.

[Experiment report](../../research/experiments/2026-12-02-bwt-tensor-residual-only.md)
