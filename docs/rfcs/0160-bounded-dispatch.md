# RFC 0160. Dispatch once from a bounded sample

A packed two-dimensional image should have a strong bitwise correlation at a nonadjacent byte distance. Can one inexpensive inspection recover the Calgary gain without trying multiple encoders?

Inspect at most the first 512 KiB. Take every 61st byte starting at index 512. Require at least 256 samples. Count differing bits against the bytes at lags 1 and 8 through 512. Select RBC1 only when the minimum over the latter lags is at most one differing bit per sample and strictly below three quarters of the lag-one count. Otherwise select LMJ2. AUTO is an encoder option. Emit the selected method's existing magic. Decode without inspection. The dispatcher has no filename, size table or external model.

Require selection of RBC1 on pic and both RFC 0158 transfer rasters. Require the total to beat PPMd on Calgary without trial encodes. Require LMJ2 on full enwik9 and no regression against LMJ2 on the RFC 0157 transfer files. Test for false positives on a fresh panel of /usr/bin/addr2line, /usr/share/common-licenses/Artistic and /usr/share/gdal/ozi_datum.csv if installed. Report any missing files. Treat the previously seen files as development inputs.

## Decision

The inspection selected the row predictor on all three rasters. It passed the Calgary and transfer gates. Retain for research. [Measurements and limitations](../../research/experiments/2026-12-12-run-mixture.md)
