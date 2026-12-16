"""RFC 0206. Time serial and paired RMG1 pieces on identical sorted input."""
import csv
import os
from pathlib import Path
import resource
import subprocess
import sys
import tempfile
import time

from checkpoint_baselines import digest
import wide_runs as wide


def measure(runner, source, target, scratch, length, workers, decode):
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    start = time.monotonic()
    with source.open("rb") as src, target.open("xb") as dst:
        wide.process_pieces(runner, b"RMG1", src, dst, scratch, length,
                            decode=decode, workers=workers)
        if src.read(1):
            raise ValueError("unconsumed bytes")
    elapsed = time.monotonic() - start
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    # This high water mark covers all children up to this point in the run.
    return (elapsed, after.ru_utime - before.ru_utime,
            after.ru_stime - before.ru_stime, after.ru_maxrss)


def main():
    runner, ordered = map(Path, sys.argv[1:])
    n = ordered.stat().st_size
    if n != 4000000:
        raise ValueError("expected the sorted four million byte prefix")
    wide.PIECE = 500000
    os.sched_setaffinity(0, {0, 1})
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow("round workers input_sha256 bytes sha256 encode_s encode_user encode_sys child_peak_to_encode_kib decode_s decode_user decode_sys child_peak_to_decode_kib exact".split())
    original = digest(ordered)
    expected = None
    for i in range(6):
        for workers in ((1, 2) if i % 2 == 0 else (2, 1)):
            with tempfile.TemporaryDirectory() as d:
                scratch = Path(d)
                code = scratch / "payload"
                out = scratch / "restored"
                enc = measure(runner, ordered, code, scratch, n, workers, False)
                dec = measure(runner, code, out, scratch, n, workers, True)
                subprocess.run(["cmp", ordered, out], check=True)
                sha = digest(code)
                if expected is not None and sha != expected:
                    raise ValueError("changed payload")
                expected = sha
                writer.writerow([i, workers, original, code.stat().st_size, sha, *enc, *dec, True])
                sys.stdout.flush()


if __name__ == "__main__":
    main()
