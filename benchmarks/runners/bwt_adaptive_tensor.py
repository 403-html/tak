#!/usr/bin/env python3
"""Measure the preregistered RFC 0107 predictive screen."""

import argparse
import csv
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from bwt_rank_tensor import MIB, load, trace

OFFSETS = (374931456, 874971136)
CALGARY = (
    "bib", "book1", "book2", "geo", "news", "obj1", "obj2", "paper1",
    "paper2", "paper3", "paper4", "paper5", "paper6", "pic", "progc",
    "progl", "progp", "trans",
)
SILESIA = ("dickens", "nci", "mozilla")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("library", "tracer", "scorer", "enwik9", "calgary", "silesia", "output"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--scratch", type=Path)
    args = parser.parse_args()
    library = load(args.library)
    inputs = [("enwik9", args.enwik9, offset, 16 * MIB) for offset in OFFSETS]
    for corpus, root, names in (
        ("Calgary", args.calgary, CALGARY),
        ("Silesia", args.silesia, SILESIA),
    ):
        for name in names:
            path = root / name
            inputs.append((corpus, path, 0, path.stat().st_size))

    measure = Path(__file__).with_name("measure.py")
    with TemporaryDirectory(dir=args.scratch) as directory, args.output.open(
        "w", encoding="ascii", newline=""
    ) as output:
        scratch = Path(directory)
        events = scratch / "scorer-events"
        timing = scratch / "timing"
        result = scratch / "result"
        writer = csv.writer(output, delimiter="\t", lineterminator="\n")
        writer.writerow([
            "corpus", "input", "offset", "input_bytes", "input_sha256", "events",
            "tbr4_bits", "short_bits", "dense_bits", "tensor_short_bits", "tensor_bits",
            "score_wall_s", "score_peak_rss_kib", "score_user_s", "score_system_s",
        ])
        for corpus, path, offset, length in inputs:
            digest, words = trace(library, args.tracer.resolve(), path, offset, length, scratch)
            count = words.size
            words.tofile(events)
            del words
            subprocess.run(
                [sys.executable, measure, "--cpu-time", "--timing", timing, "--stdout",
                 result, args.scorer.resolve(), events],
                check=True,
            )
            scores = result.read_text(encoding="ascii").strip().split("\t")
            if int(scores[0]) != count:
                raise ValueError(f"{path}: scorer event count differs from trace")
            usage = timing.read_text(encoding="ascii").strip().split("\t")
            writer.writerow([corpus, path.name, offset, length, digest, *scores, *usage])
            output.flush()


if __name__ == "__main__":
    main()
