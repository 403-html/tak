#!/usr/bin/env python3
"""Prepare and decode experimental TWD2 artifacts around the TK32 codec."""

import argparse
from collections import Counter
from pathlib import Path
import re
from shutil import copyfileobj
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
import zlib

BLOCK_BYTES = 64 << 10
TRAIN_BYTES = 8 << 20
MAX_OUTPUT = (1 << 32) - 1
MAX_WRAPPER = 8 << 30
MARKER = b"\xff"
MAGIC = b"TWD2"
HEADER = struct.Struct("<4sQIB")
WORD = re.compile(rb"[A-Za-z]+")


def blocks(source):
    while block := source.read(BLOCK_BYTES):
        yield block


def read_exact(source, length):
    data = source.read(length)
    if len(data) != length:
        raise ValueError("truncated TWD2 header")
    return data


def prepare(input_path, transformed_path, header_path, *, block_coverage=False):
    with input_path.open("rb") as source:
        counts = Counter()
        for _ in range(TRAIN_BYTES // BLOCK_BYTES):
            block = source.read(BLOCK_BYTES)
            if not block:
                break
            words = (word for word in WORD.findall(block) if 4 <= len(word) <= 32)
            counts.update(set(words) if block_coverage else words)
        words = sorted(counts, key=lambda word: (-counts[word] * (len(word) - 2), word))[:255]
        codes = {word: bytes((255, index)) for index, word in enumerate(words)}
        source.seek(0)
        crc = 0
        length = 0
        with transformed_path.open("xb") as transformed:
            for block in blocks(source):
                length += len(block)
                if length > MAX_OUTPUT:
                    raise ValueError("TWD2 input limit exceeded")
                crc = zlib.crc32(block, crc)
                escaped = block.replace(MARKER, MARKER * 2)
                transformed.write(WORD.sub(lambda match: codes.get(match[0], match[0]), escaped))
    with header_path.open("xb") as header:
        header.write(HEADER.pack(MAGIC, length, crc, len(words)))
        for word in words:
            header.write(bytes((len(word),)))
            header.write(word)


def read_header(source, limit):
    magic, length, crc, count = HEADER.unpack(read_exact(source, HEADER.size))
    if magic != MAGIC:
        raise ValueError("invalid TWD2 magic")
    if not 0 <= length <= limit <= MAX_OUTPUT:
        raise ValueError("TWD2 output limit exceeded")
    words = []
    for _ in range(count):
        word_length = read_exact(source, 1)[0]
        if not 4 <= word_length <= 32:
            raise ValueError("invalid TWD2 word length")
        word = read_exact(source, word_length)
        if not WORD.fullmatch(word) or word in words:
            raise ValueError("invalid or duplicate TWD2 word")
        words.append(word)
    return length, crc, words


def restore(source, output, length, expected_crc, words):
    crc = 0
    pending_marker = b""
    for block in blocks(source):
        data = pending_marker + block
        pending_marker = b""
        restored = bytearray()
        start = 0
        while (marker := data.find(MARKER, start)) != -1:
            restored.extend(data[start:marker])
            if marker + 1 == len(data):
                pending_marker = MARKER
                start = len(data)
                break
            code = data[marker + 1]
            if code == 255:
                restored.extend(MARKER)
            elif code < len(words):
                restored.extend(words[code])
            else:
                raise ValueError("invalid TWD2 dictionary index")
            start = marker + 2
        restored.extend(data[start:])
        length -= len(restored)
        if length < 0:
            raise ValueError("TWD2 output exceeds the declared length")
        crc = zlib.crc32(restored, crc)
        output.write(restored)
    if pending_marker or length:
        raise ValueError("truncated TWD2 output")
    if crc != expected_crc:
        raise ValueError("TWD2 checksum mismatch")


def decode(codec, artifact, limit, output, scratch):
    with artifact.open("rb") as source:
        if artifact.stat().st_size > MAX_WRAPPER:
            raise ValueError("TWD2 artifact limit exceeded")
        length, crc, words = read_header(source, limit)
        maximum = min(2 * length, MAX_OUTPUT)
        if scratch is None:
            decode_payload(codec, artifact, maximum, output, length, crc, words, source.tell())
        else:
            with TemporaryDirectory(dir=scratch) as directory:
                inner = Path(directory) / "payload.tk32"
                with inner.open("xb") as payload:
                    copyfileobj(source, payload, BLOCK_BYTES)
                decode_payload(codec, inner, maximum, output, length, crc, words)


def decode_payload(codec, artifact, maximum, output, length, crc, words, offset=None):
    command = [str(codec), "decode-variable-order", str(artifact), "-", "--max-output", str(maximum)]
    if offset is not None:
        command.extend(("--offset", str(offset)))
    with subprocess.Popen(command, stdout=subprocess.PIPE) as child:
        try:
            restore(child.stdout, output, length, crc, words)
        except (OSError, ValueError):
            child.kill()
            raise
        if child.wait():
            raise ValueError("embedded TK32 decoder failed")


def select(plain, wrapped):
    if wrapped.stat().st_size < plain.stat().st_size:
        return wrapped
    return plain


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subcommands = parser.add_subparsers(dest="operation", required=True)
    forward = subcommands.add_parser("prepare")
    forward.add_argument("input", type=Path)
    forward.add_argument("transformed", type=Path)
    forward.add_argument("header", type=Path)
    forward.add_argument("--block-coverage", action="store_true")
    reverse = subcommands.add_parser("decode")
    reverse.add_argument("codec", type=Path)
    reverse.add_argument("artifact", type=Path)
    reverse.add_argument("--max-output", type=int, required=True)
    reverse.add_argument("--scratch", type=Path, help="copy the payload to this directory before decoding")
    choose = subcommands.add_parser("select")
    choose.add_argument("plain", type=Path)
    choose.add_argument("wrapped", type=Path)
    args = parser.parse_args()
    try:
        if args.operation == "prepare":
            prepare(args.input, args.transformed, args.header, block_coverage=args.block_coverage)
        elif args.operation == "decode":
            decode(args.codec, args.artifact, args.max_output, sys.stdout.buffer, args.scratch)
        else:
            print(select(args.plain, args.wrapped))
    except (OSError, ValueError) as error:
        print(f"word_dictionary: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
