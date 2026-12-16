# RFC 0214. Recover a second stride from recurring longer matches

The short stride can identify fields within records but fails to
represent dependencies across groups of records. Repeated eight-byte
substrings on the spreadsheet often have a second, much larger
spacing. Infer it online without embedding either distance. For
short-stride regions keep a histogram of previous four-byte match
distances above 512 through 8192, resetting every 1024 bytes.
Use the running mode after four votes. Break ties by retaining the
first to reach that count. Compare keys that use the current byte
from the older row with keys that combine the two stride directions.
Retain the 0213 cross control and gates. Require the selected
variant to improve the spreadsheet before testing sequences.

## Decision

Reject for selection. Joint improved on the cross control but missed
method 5. Test the calibration mismatch next.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
