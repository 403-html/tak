#!/usr/bin/env python3
"""Measure and select existing TK32 artifacts from a bounded set of encoders."""

import argparse
from hashlib import sha256
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from byte_shuffle import ENCODERS, LIMIT, ROW_STRIDES, SCREEN_ARTIFACT_LIMIT, WIDTHS, bounded_read

WRAPPER = Path(__file__).with_name("byte_shuffle.py")
HEADER = (
    "file\tinput_sha256\tinput_bytes\tencoder\twidth\tartifact_bytes\tartifact_sha256\t"
    "encode_seconds\tencode_rss_kib\tdecode_seconds\tdecode_rss_kib\texact\tselected"
)


def timed(directory, *args):
    timing = directory / "timing"
    subprocess.run(
        [
            sys.executable, WRAPPER.with_name("measure.py"),
            "--timing", timing, "--stdout", directory / "stdout",
            sys.executable, WRAPPER, *args,
        ],
        check=True,
    )
    return timing.read_text(encoding="ascii").strip().split("\t")


def screen_file(codec, source, encoders, widths, row_encoders):
    original = bounded_read(source, LIMIT)
    digest = sha256(original).hexdigest()
    rows = []
    with TemporaryDirectory() as directory:
        stage = Path(directory)
        artifact = stage / "artifact"
        restored = stage / "restored"

        def trial(encoder, width):
            enc = timed(stage, "encode", codec, source, artifact, str(width), "--encoder", encoder)
            dec = timed(stage, "decode", codec, artifact, restored, str(len(original)))
            if bounded_read(restored, len(original)) != original:
                raise ValueError(f"round-trip mismatch in {source.name}: {encoder}, width {width}")
            data = bounded_read(artifact, SCREEN_ARTIFACT_LIMIT)
            rows.append(
                (source.name, digest, len(original), encoder, width, len(data),
                 sha256(data).hexdigest(), *enc, *dec, "true")
            )
            artifact.unlink()
            restored.unlink()

        if widths:
            for width in widths:
                trial(ENCODERS[0], width)
            width = min(rows, key=lambda row: row[5])[4]
            for encoder in encoders[1:]:
                for candidate_width in (0, width) if width else (0,):
                    trial(encoder, candidate_width)
        for encoder in row_encoders:
            for stride in ROW_STRIDES:
                trial(encoder, stride)
    selected = min(range(len(rows)), key=lambda index: rows[index][5])
    for index, row in enumerate(rows):
        print(*row, str(index == selected).lower(), sep="\t", flush=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("codec", type=Path)
    parser.add_argument("dataset", type=Path)
    parser.add_argument("--literal-runs", action="store_true")
    parser.add_argument("--identity-only", action="store_true")
    parser.add_argument("--row-prediction", action="store_true")
    parser.add_argument("--deep-chain", action="store_true")
    parser.add_argument(
        "--row-only", choices=ENCODERS, metavar="ENCODER",
        help="run only row-stride trials with this encoder",
    )
    args = parser.parse_args()
    if args.identity_only and args.row_prediction:
        parser.error("--row-prediction requires transform trials")
    encoders = ENCODERS[:4] if args.literal_runs else ENCODERS[:2]
    if args.deep_chain:
        encoders += (ENCODERS[4],)
    widths = (0,) if args.identity_only else WIDTHS
    row_encoders = ENCODERS[:2] if args.row_prediction else ()
    if args.row_only:
        if args.literal_runs or args.identity_only or args.row_prediction or args.deep_chain:
            parser.error("--row-only cannot be combined with other trial options")
        widths = ()
        row_encoders = (args.row_only,)
    print(HEADER, flush=True)
    for source in sorted(args.dataset.iterdir()):
        screen_file(args.codec, source, encoders, widths, row_encoders)


if __name__ == "__main__":
    main()
