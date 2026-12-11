# RFC 0141. Condition trust on the preceding run length

A repeated BWT symbol means several consecutive sorted suffixes have the same predecessor byte. A singleton and a repeated run with the same front byte can indicate different reliability of the local alphabet for the next rank. Test this causal dependency without increasing tensor rank. Keep the RFC 0138 smoothed hot marginal and immediate long marginal. Split only the hot lane by whether the immediately preceding completed run had length one. Keep the long lane shared. No side information is needed. The unsplit control uses exactly the RFC 0138 calculation.

Freeze the binary partition before scoring. Give the RFC 0140 smoothed classical simplex control the same previous-run flag by splitting its lanes. Score all Calgary files, the three enwik9 windows and RFC 0140's two transfer panels. Advance to physical streams if the split factorized model beats its unsplit parent on all four pooled panels and beats the matched classical control on the windows. Freeze a third transfer panel comprising /usr/bin/strip, /etc/mime.types and /usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf for physical validation.

## Decision

| Panel | Split minus unsplit, ideal bytes | Split classical minus unsplit, ideal bytes |
|---|---:|---:|
| Calgary | +141.2 | +427.0 |
| Transfer | +137.1 | +389.9 |
| enwik9 | +1,627.1 | +12,779.4 |
| Reserved | +129.3 | +732.5 |

Splitting trust by the previous run length increased loss on Calgary and transfer. Reject the extra state before stream development. Run the same offline probe with --rank-probe persistence. [All scores](../../benchmarks/reports/raw/2026-12-11-run-persistence.tsv)
