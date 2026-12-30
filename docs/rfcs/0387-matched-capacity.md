# RFC 0387. Compare deep directly against dense

Both RFC 0386 arms were slower than the earlier extendedcopy
reference. Is deep competitive with the retained dense Dp78
implementation when measured concurrently? The different
control cannot reverse the previous timing rejection.

Freeze deep. Re-encode and decode the same sorted piece with
both native builds side by side. Require identical original
payloads, exact restoration, at most 10% extra decode time and
a size deficit below 0.01% against dense to justify checking
the smaller memory profile on complete streams. Deep is known
to be 1,386 bytes larger here. This is exploratory.

Use the same resource limits as RFC 0385. On complete streams
repeat the RFC 0382 direct comparison. Require smaller complete
sums on development, endpoints and Calgary before repeated
decoder checks. Stop on any failed sum. Do not select a
replacement from these familiar inputs.

## Decision

Reject the native build for full validation. All three size
sums fell, but endpoint and Calgary median decode times grew
10.81% and 11.70%. Only two Calgary pairs met the time gate.
See the [report](../../research/experiments/2026-12-30-capacity.md).
