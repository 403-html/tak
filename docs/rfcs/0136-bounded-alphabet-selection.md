# RFC 0136. Choose an alphabet profile with bounded sample encoding

RFC 0135 found that MSC1 wins on enwik9 while ALC1 wins on some structured files. Test whether a small sample predicts the smaller complete stream without file names or format detection.

For inputs below 128 KiB use MSC1 without search. Otherwise concatenate three 8 KiB slices starting at zero, floor((length − 8192)/2) and length − 8192. Encode this single sample once with each profile. Choose the shorter complete sample stream. Resolve ties in favor of MSC1. Encode the original with the selected profile. Its existing header identifies the decoder. This research selector requires seekable input.

Freeze the rule before measuring. Screen all Calgary files, the three RFC 0135 structured files and one independent five-file panel (magic.mgc, gdalvrt.xsd, objdump, tzdata.zi and freedesktop.org.xml). Validate the choice on full enwik9 using the verified RFC 0135 streams. Compare the selected total with both fixed profiles and with the per-file minimum. Require savings against the better fixed profile on both structured panels, and no regression against fixed MSC1 on Calgary or enwik9. Keep failed cells. Record selection time separately from the selected full encode. Reuse earlier full runs only on identical input hashes. Do not change the default or assign a format identifier.

## Decision

Reject this rule for a general-purpose profile. The structured panel exceeded fixed ALC1 by 3,449 bytes. The five-file transfer panel tied fixed MSC1 while incurring extra encode time. [Experiment](../../research/experiments/2026-12-11-bounded-alphabet.md)
