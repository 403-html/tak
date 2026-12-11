"""Measure the RFC 0136 sample choice. Run from any directory on a seekable file."""

import argparse
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

SLICE_BYTES = 8192
MIN_INPUT_BYTES = 128 * 1024
WRAPPER = Path(__file__).with_name("block_runs.py")


def select(source, library, model):
    start = time.monotonic()
    size = source.stat().st_size
    sizes = {}
    profile = "MSC1"
    if size >= MIN_INPUT_BYTES:
        with tempfile.TemporaryDirectory() as directory:
            sample = Path(directory) / "sample"
            with source.open("rb") as reader, sample.open("wb") as writer:
                for offset in (0, (size - SLICE_BYTES) // 2, size - SLICE_BYTES):
                    reader.seek(offset)
                    block = reader.read(SLICE_BYTES)
                    if len(block) != SLICE_BYTES:
                        raise ValueError("input shortened during sampling")
                    writer.write(block)
            for candidate in ("MSC1", "ALC1"):
                artifact = Path(directory) / candidate
                subprocess.run(
                    [sys.executable, WRAPPER, "encode", library, model,
                     sample, artifact, candidate], check=True
                )
                sizes[candidate] = artifact.stat().st_size
            profile = min(sizes, key=sizes.get)
    return {
        "profile": profile,
        "sample_bytes_per_profile": 3 * SLICE_BYTES if sizes else 0,
        "sample_artifacts": sizes,
        "selection_seconds": time.monotonic() - start,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("source", "library", "model"):
        parser.add_argument(argument, type=Path)
    args = parser.parse_args()
    print(json.dumps(select(args.source, args.library, args.model)))
