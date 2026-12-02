# RFC 0098: Search the full TK32 match window

- Status: Rejected at the pooled size gate
- Date: 2026-12-02
- Scope: Maximum-compression encoder research
- Format change: None

The TK32 decoder accepts match distances up to 64 MiB.
The RFC 0055 encoder retains chain links for 8 MiB. Test
whether keeping links for up to 64 MiB finds useful longer
matches in TWD9-transformed data. Keep the 64-probe cap,
the existing parser, the previous tie rules, and the same
TWD9 transform. The link array uses at most 256 MiB. Short
inputs need only enough links to cover their complete extent.

Compare against the 8 MiB search on the same two RFC 0097
64 MiB enwik9 windows and the Silesia transfer input.
Use 32 banks in both arms. Decode every candidate with the
existing decoder. Charge every byte in the complete TWD9
artifact. Advance if the pooled development windows save
at least 0.25% and all candidates restore exactly below
1 GiB peak process RSS in both directions. Report the
transfer result. Only retain a full enwik9 candidate if it
saves bytes, restores exactly, and meets the cap.

## Screening result

The full chain saves 1,870 bytes (0.006%) across the two
enwik9 windows and 77 bytes on the Silesia input. All three
candidate artifacts restore exactly with the existing decoder.
The candidate misses the 0.25% size gate. Keep the 8 MiB
chain and preserve the experimental patch.

[Experiment report](../../research/experiments/2026-12-02-tk32-full-match-chain.md)
