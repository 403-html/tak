# RFC 0135. Encode the two alphabet timescales

RFC 0134 tests whether the useful memory length changes across visits to the same front byte. Freeze the two windows and compare integer-coded complete streams. Both profiles use the RLC1 base. MSC1 uses the two-state posterior at the timescale layer and MSS1 smooths it. Compare each to ALC1. Test Calgary, the three RFC 0134 windows and its transfer files. Reserve /usr/bin/od, the GFDL-1.2 license and DejaVuSerif-Bold.ttf for one more independent panel. Require MSC1 to beat both controls on every pooled panel with exact restoration under a 1 GiB process limit before a full enwik9 run.

## Decoder

Use RFC 0131 framing, block reset and rank intervals. Maintain the counts of each symbol over the last 16 and 256 completed runs. Initialize one long-window weight w=32768 for each front byte and use Q=65536. Use RLC1 alone when fewer than two distinct short-window symbols exist. Otherwise initialize short mass a=floor(3(Q−w)/8) and long mass b=floor(3w/8). Exclude the current front byte from both root intervals.

Before each bit, for each window let n be the mass under the current prefix and z the zero-branch mass. Set its zero frequency to floor((4096z+floor(n/2))/n) when n>0 and to base frequency p otherwise. Call these frequencies s and l. Compute T=(Q−a−b)p+as+bl. Code with clamp(floor((T+Q/2)/Q),1,4095). On a one bit replace T, s and l by their complements in 4096Q, 4096 and 4096. Set a'=min(Q−1,floor(Qas/T)), then b'=min(Q−1−a',floor(Qbl/T)). Reserve at least one base unit, so T is always positive for either observed bit. Use unsigned 64-bit intermediates. Feed the original base the decoded bit. When both cache masses are zero, use p through the remaining rank bits.

After the rank compute t=b+floor((Q−a−b)w/Q) and v=128+floor(65280t/Q). MSC1 stores v for the front byte. MSS1 stores floor((31w+v+16)/32). Append the actual symbol to both windows, including when rank mixing was inactive. Code length with RLC1. No learned parameters are transmitted.

Use the RFC 0131 conformance trace (512 runs, 3846 frequencies, FNV-1a on numerical frequencies). Direct enumeration of eligible symbol paths gives hexadecimal c2ad20c06a8a92cb for MSC1 and daafb2973f43842f for MSS1.

## Decision

The smallest verified full enwik9 stream is MSC1 at 183,584,938 bytes. Keep ALC1 available for the structured inputs on which it is smaller. [Full results](../../research/experiments/2026-12-10-alphabet-timescale-streams.md)
