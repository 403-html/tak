# Block-level output accounting in TK32

[RFC 0069](../../docs/rfcs/0069-tk32-block-output-accounting.md)
tests whether recording the validated end of each block
can replace the per-byte output counter update.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 2.130 | 3.111 | 59,884 | 2.151 | 3.081 | 60,012 |
| reymont, 64 probes | 1,335,740 | 1.670 | 3.969 | 60,012 | 1.654 | 4.007 | 60,012 |
| enwik9 window, 16 probes | 2,376,688 | 3.020 | 2.778 | 50,284 | 3.233 | 2.594 | 50,284 |
| enwik9 window, 64 probes | 2,358,044 | 3.287 | 2.552 | 50,156 | 3.225 | 2.601 | 50,284 |

Decode and comparison median sums rise 2.408% on the enwik9
window and 0.135% on held-out reymont. The 16-probe enwik9
stream exceeds the individual slowdown cap. All 48 decodes
restore exactly, and all four candidate encodes reproduce.
Reject the candidate at the paired screen.

## Reproduction

Start from `c3b68f3`. Replace the streaming decoder's
`ensure_remaining_u64` with a helper returning the checked
sum of the current position and block length. Apply the
same declared-output limit. Record the returned position
after writing a whole block. Remove the counter update in
`StreamOutput::push`. Keep all other operations in place.

Use the four frozen artifacts from the
[RFC 0067 experiment](2026-11-30-tk32-match-update-path.md).
Time the decode and streaming comparison with
`benchmarks/runners/run-tk32-decode-pairs.sh`. Run one
warm-up and five measured repetitions per arm and input.
Exclude warm-ups from the medians and peak process RSS.

Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64), three
visible logical CPUs, two-CPU quota, 10,207,480 KiB visible
RAM, 8 GiB cgroup limit, Rust 1.85.0, Python 3.12.14,
and one codec thread.

- [Raw paired trials and binary digests](../../benchmarks/reports/raw/2026-11-30-tk32-block-output-accounting.tsv)
