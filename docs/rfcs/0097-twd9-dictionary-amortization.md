# RFC 0097: Measure TWD9 dictionary costs on longer inputs

- Status: Full enwik9 verification in progress
- Date: 2026-12-02
- Scope: Maximum-compression encoder research
- Format change: None

RFC 0096 found smaller TK32 payloads with 64 banks in both
16 MiB enwik9 windows. The extra serialized dictionary made
both complete files larger. Test whether the smaller payload
pays for the fixed header on longer, physically encoded files.
Keep the same 16 MiB distributed training, TK32 search, and
existing TWD9 decoder. Compare 32 and 64 banks.

Use 64 MiB windows starting at byte offsets 124,999,680 and
624,951,296 in enwik9. Use the independent Silesia files
Dickens, Reymont, Samba and XML concatenated in that order
as a separate transfer input. Count the complete dictionary
and stream for both settings. Compare every restored byte.
Advance 64 banks to full enwik9 if the two windows together
save at least 0.25% and all encode and decode measurements
stay under 1 GiB peak process RSS. Report the transfer result
and keep the existing choice on independent inputs where it
is smaller. Retain the full enwik9 candidate only if it saves
bytes, restores exactly and meets the same memory cap.

## Screening result

Sixty-four banks save 250,603 bytes (0.772%) across the two
enwik9 windows and 6,205 bytes on the Silesia input. All
six artifacts restore exactly. Peak process RSS stays below
1 GiB. Advance 64 banks to full enwik9.

[Experiment report](../../research/experiments/2026-12-02-twd9-dictionary-amortization.md)
