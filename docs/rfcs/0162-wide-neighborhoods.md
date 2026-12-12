# RFC 0162. Separate the sort extent from the probability model reset

Test a 500,000,000-byte suffix neighborhood with RFC 0161. Retain the joint-state LMJ2 model, resetting it every 125,000,000 sorted bytes to bound its allocations. This also changes reset frequency. Use a matched product control with the same partition. Require full-file exact recovery, less than 1 GiB per process and a smaller enwik9 artifact than AUTO. Test Calgary, both libtiff rasters and the RFC 0160 fresh panel before full scale. Require matching old AUTO hashes on these small inputs. Check the sort and inverse on unseen transfer data before selecting a larger block. Fail on any restoration error. Record size, time and memory together. The encoder can be slow on long common prefixes. Do not select this method for the normal CLI.

## Decoder

Use the RFC 0159 12-byte header with ASCII LMJ3 or LMP3 and an unsigned little-endian 64-bit total length capped at 4294967295 and the supplied output limit. All subsequent integers are unsigned 32-bit little-endian. Until the remaining length is zero, read the primary index and CRC-32 of the original block as in RFC 0159. The length is the smaller of 500,000,000 and the remaining length. Require primary in 1 through length.

Fill the sorted block in order. Take the smaller of 125,000,000 and the unfilled length for each piece. Read a coded length in 1 through twice the piece length plus eight and that many bytes. Decode as a fresh LMJ2 or LMP2 payload respectively with the exact piece output length. Join the pieces, invert per RFC 0161, verify the CRC before emitting the block and subtract its length. Reject all short reads, invalid fields or cycles, failed model decodes, checksum mismatches and trailing bytes. Empty streams contain only the header. No external model or index is transmitted.

## Selection

AUTO3 applies RFC 0160. Retain RBC1 when selected. Keep LMJ2 for inputs up to 200,000,000 bytes. Otherwise use LMJ3. The comparison arm PROD3 makes the same decisions with LMP2 and LMP3. Automatic modes are encoder options only. Count full physical artifacts and all selection work.

## Decision

The wider sort and shorter resets passed the size and restoration gates within the process limit. Retain for research. [Measurements and limitations](../../research/experiments/2026-12-12-compact-inverse.md)
