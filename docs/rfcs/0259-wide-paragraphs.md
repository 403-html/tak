# RFC 0259. Separate long wrapped lines from short dialogue

RFC 0257 confused a play with wrapped prose. The winning window
ended at 53 characters for that play and 70 or more on the other
changed files. Test the same rule with a minimum line content
length of 64 in the additional byte test. Keep the original line
count test for all widths. This is a tuned hypothesis. A short
line can still be prose. Never use a filename or corpus identity.

Use NCACHE with the RFC 0258 arithmetic as control. Keep the
same decoder, CRC and limits. Test complete artifacts against
the recorded max6 Calgary sizes including each individual file.
Require 18 strict wins, both corpus totals below NCACHE, all 29
files below ZPAQ method 5 and lower median total times in both
directions than method 5 on both corpora. Report the twofold
test separately. Reject any restoration failure, process over
1 GB or member above 1.25 times xz. Repeat both corpora, the
existing transfer panels and two files reserved for this rule,
/usr/bin/expand and /usr/share/common-licenses/GPL-3.

## Additional transfer check

After freezing the implementation, screen Python source, ISO
currency JSON, a license, a design PDF, a binary and their
deterministic tar together. Include the same xz guard. Compare
with NCACHE and method 5 to distinguish gains from the selector.
Use this panel for transfer only. Some system files can overlap
earlier research.

## Selection rule

Use small-prose with the [RFC 0256 decoder](0256-short-row-cache.md).
After the raster test fails, count LF-terminated lines in the
first 65536 bytes. Ignore a final partial line. Let n be their
count, T their total bytes including LF, and H(i) the number
with i bytes before LF. Require at least 64 lines for folding.
Use CW10 if either condition holds for some integer w.

- For 40 through 120, twice the sum of H(i) from w−9 through w
  is at least n. This is the original criterion.
- For 73 through 120, five times the sum of (i+1) H(i) over
  the same window is at least 2T.

Otherwise use CN10. There are no trial encodes and no extra
bytes. Reject malformed input as in RFC 0256. The selector
changes no decoder operation or public identifier.

## Decision

Keep NPROSE for small-file research. It won all 18 Calgary
size comparisons against max6. It beat method 5 on all 29
sizes and more than halved corpus times in both directions.
The selector itself did not improve the transfer panels.
It added 935 bytes to the world192.txt prefix. Keep NCACHE
as the control. See the [experiment](../../research/experiments/2026-12-19-cache.md).
