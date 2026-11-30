# RFC 0054: Group packed raster columns for TK32

- Status: Retained for independent-file research selection
- Date: 2026-11-30
- Scope: Research transform around TK32

## 1. Hypothesis

RFC 0053 reduces the Calgary gap to xz -9 to 2,586 bytes.
Calgary pic remains 8,367 bytes above its individual xz stream.
RFC 0039's row predictor can leave long vertical runs split by
the row stride. A column scan can put those bytes next to each
other. Test the column scan alone and after row XOR.

## 2. Trial plan

Use the fixed 216-byte fax stride from RFC 0039. Within each
existing 64 KiB block, scan columns across tiles of 8 or 32
rows. Compare both heights with and without row XOR across
the block. Try the 16-position and 64-position match chains.
Freeze all arms before screening. Use the same eight candidate
settings on Calgary pic and the two independent RFC 0053 fax
rasters. Also re-run the retained controls on these inputs
and verify their recorded digests. Charge the entire wrapper,
including metadata and the original checksum. On ties keep
the previous selection.

Require exact restoration and peak RSS below 1 GiB on every
trial. Advance only if Calgary pic improves by at least 1% and
the two independent rasters together improve by at least 0.25%.
A passing result advances to the full independent-file Calgary
and Canterbury comparison under RFC 0053 accounting. Retain only
a result that saves bytes on Calgary with no Canterbury regression.
Evaluate enwik9 separately if there is evidence that this raster
transform applies to the text corpus. Use one measured run per trial.

## 3. Decoder procedure

The experimental TRC1 wrapper has a 10-byte header followed by
one complete TK32 stream that ends at physical EOF. Each field
occupies whole bytes, with no bit padding.

| Offset | Size in bytes | Field |
|---:|---:|---|
| 0 | 4 | ASCII magic TRC1 |
| 4 | 2 | Unsigned mode, little-endian |
| 6 | 4 | CRC-32/ISO-HDLC of original bytes, little-endian |
| 10 | Remaining | Complete TK32 stream |

| Mode | Rows per tile | Row XOR before the scan |
|---:|---:|:---|
| 400 | 8 | No |
| 401 | 32 | No |
| 402 | 8 | Yes |
| 403 | 32 | Yes |

The decoder MUST reject all other mode values, truncated headers,
invalid inner streams, and integrity failures. It MUST reject a
wrapper larger than 8 GiB. The caller's output limit is an integer
from 0 to 2^32 − 1 bytes. The inner decoder MUST enforce it.

After decoding TK32, split the restored scan bytes into 65,536-byte
blocks and a possible final short block. Split each block into tiles
of 216 times the mode's row count and a possible final short tile.
For each tile, read columns in ascending order. Within column c,
place successive bytes at offsets c, c + 216, c + 432, and so on
until the offset reaches the tile size. A column with no positions
consumes no bytes. The scan neither adds nor removes bytes.

For modes 402 and 403, after reversing the scan for the entire
block, reconstruct bytes in ascending order. Copy its first 216
bytes, or the entire block if shorter. For each later byte, XOR
that byte with the reconstructed byte 216 positions earlier.
Restart the predictor at each block. Verify the original CRC before
copying the restored result to the destination.

Existing wrappers keep their identifiers and decoder rules.
TRC1 has no TAK-C identifier.

## 4. Raster screen result

The retained TAK profile makes a 50,367-byte artifact for Calgary
pic. The column scan reduces it to 34,966 bytes. The two independent
rasters go from 76,002 to 72,284 bytes combined. All three choose
32 rows with no row XOR. All 66 trials restore exactly.

## 5. Full-corpus selection

Append the same eight trials to the retained RFC 0053 trials on
every file. Use identical trial order for every file. Select the
smallest complete stream, with preference for the earlier trial
on a tie. The selector uses measured size and does not use the
filename, extension, or image metadata. Measure both the cost of
all encoding trials and the cost of decoding the selected stream.

Re-measure xz -9 with one thread on all 18 Calgary files. Charge
the physical .xz and TAK trial streams without decoder programs.
Record SHA-256, wall time, process peak RSS, and exact restoration
for both methods. Use the independent Canterbury split from
RFC 0053 to check transfer outside the fax images.

## 6. Full-corpus result

The automatic selection produces 873,045 bytes on Calgary and
559,757 bytes on independent Canterbury. Only Calgary pic
selects the new mode. The full Calgary aggregate is 12,671 bytes
below the matched single-threaded xz -9 result. All corpus trials
restore exactly. The experiment retains the selection and stops
at the Calgary target. The raster hypothesis has no observed
application to the text files in this screen.

[Experiment report](../../research/experiments/2026-11-30-raster-column-scan.md)
