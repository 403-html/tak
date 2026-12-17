# RFC 0226. Separate field keys from calibration cost

The RFC 0225 compact pilot passed the size screen. Its time margin
on bible.txt was narrow. Test whether the four coarse calibration
rows provide enough information to justify their cost. Compare
the compact 16-key model with the RFC 0205 three-row calibration.
Then keep only the first seven orders, current word, current with
prior word, prior word with last byte, and structural keys 0 and 7.
Also test these twelve keys with full calibration. Hold the count
table at 2^21 trees. Use the same Large Corpus gates as 0225.
Choose the lowest sum of screen decode times among models that
beat both text sizes and peak limits. Freeze before repeated timing.
Keep all attempts. Use version9.txt, UnicodeData.txt, the dpkg log
and TeX Live doc.html for transfer. Force the text models on the
log too if it falls below the automatic size threshold.

## Decision

Reject CF12 for promotion. The 16-key three-row arm passed screening.
Repeated runs beat method 5 on every aggregate metric but missed
bible.txt decode time and both world192.txt times. Neither twelve-key
screen passed the size gate. CF12 and its SF12 payload were disposable.
[Full costs](../../research/experiments/2026-12-17-field-budget.md).
