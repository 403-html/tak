# RFC 0096: Increase the TWD9 dictionary capacity

- Status: Verified on full enwik9 and superseded there by RFC 0097
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: Add two permitted bank counts to the experimental TWD9 wrapper

The sixteen-bank TWD9 candidate covers more words than the
four-bank candidate. Test whether 32 and 64 banks save more
bytes after charging for the larger dictionary and the extra
literal escapes. Use the same scoring, code widths, training
budget, alphabet eligibility and TK32 encoder as RFC 0095.

Permit bank counts 32 and 64 in the TWD9 header. All other
fields and decoder rules follow RFC 0095. The dictionary limit
is respectively 8,288 or 16,480 entries. Older TWD9 decoders
reject the additional bank counts as unsupported. Existing
four-bank and sixteen-bank artifacts remain decodable.

Compare both arms with the screened sixteen-bank control on
the same two enwik9 windows and Silesia Dickens and Samba.
Require a pooled enwik9 savings of at least 0.25% and a gain
on one of the Silesia inputs. Charge the complete artifact.
Require exact restoration and under 1 GiB peak process RSS.
Advance the smallest passing arm to full enwik9. Keep the
smaller verified full artifact if both candidates restore exactly
and meet the memory limit. Keep the earlier profile on a tie.

## Screening result

Thirty-two banks save 32,467 bytes (0.384%) across the two
enwik9 windows and 2,331 bytes on Dickens. Samba grows by
14,781 bytes. The 64-bank candidate grows on both enwik9
windows. All eight streams restore exactly and meet the peak
process RSS limit. Advance the 32-bank arm.

[Experiment report](../../research/experiments/2026-12-01-twd9-dictionary-capacity.md)

## Full enwik9 result

The 32-bank artifact uses 215,553,087 bytes. It saves
3,350,875 bytes against sixteen banks and 14,224,312
bytes against RFC 0091. It is 121,109 bytes smaller than
the measured xz -9 artifact. All 1,000,000,000 restored
bytes match the original and peak process RSS stays below
1 GiB in both directions. Retain 32 banks.

The [follow-up xz measurements](../../research/experiments/2026-12-01-enwik9-xz-references.md)
record 213,370,900 bytes with explicit `xz -9 -T1` and
199,435,536 bytes with a larger dictionary.
