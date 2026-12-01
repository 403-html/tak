#!/usr/bin/env python3
"""Experimental TWD9 word dictionary around a TK32 stream."""

import argparse
from collections import Counter
from pathlib import Path
import re
import struct
import subprocess
import sys
import zlib

from word_dictionary import (
    EXCLUDED, EXPANDED_BYTES, MARKER, MAX_OUTPUT, MAX_WRAPPER, TRAIN_BYTES,
    WORD, blocks, read_exact, training_blocks,
)

HEADER = struct.Struct("<4sQIHB")
MAGIC = b"TWD9"
SHORT_SLOTS = 96
BANK_COUNTS = (4, 16, 32, 64)


def prepare(input_path, transformed_path, header_path, bank_count):
    counts = Counter()
    frequencies = Counter()
    with input_path.open("rb") as source:
        for block in training_blocks(source, True, 2 * TRAIN_BYTES):
            counts.update(word for word in WORD.findall(block) if 3 <= len(word) <= 32)
            frequencies.update(block)
        adaptive = bytes(sorted((byte for byte in range(256) if byte not in EXCLUDED),
                                key=lambda byte: (frequencies[byte], byte))[:64 + bank_count])
        palette = EXPANDED_BYTES + adaptive[:64]
        prefixes = adaptive[64:]
        short = sorted(counts, key=lambda word: (-counts[word] * (len(word) - 1), word))
        words = short[:SHORT_SLOTS]
        long = [(count * (len(word) - 2) - len(word) - 1, word)
                for word, count in counts.items() if len(word) >= 4]
        selected = set(words)
        long = sorted(((-score, word) for score, word in long if score > 0 and word not in selected))
        words.extend(word for _, word in long[:256 * bank_count])
        codes = {word: bytes((code,)) for word, code in zip(words, palette)}
        for index, word in enumerate(words[SHORT_SLOTS:]):
            codes[word] = bytes((prefixes[index >> 8], index & 255))
        codes.update({bytes((byte,)): bytes((255, index))
                      for index, byte in enumerate(palette + prefixes)})
        codes[MARKER] = MARKER * 2
        tokens = re.compile(rb"[A-Za-z]+|[" + re.escape(palette + prefixes + MARKER) + b"]")
        crc = length = 0
        source.seek(0)
        with transformed_path.open("xb") as transformed:
            for block in blocks(source):
                length += len(block)
                if length > MAX_OUTPUT:
                    raise ValueError("TWD9 input limit exceeded")
                crc = zlib.crc32(block, crc)
                transformed.write(tokens.sub(lambda match: codes.get(match[0], match[0]), block))
    with header_path.open("xb") as header:
        header.write(HEADER.pack(MAGIC, length, crc, len(words), bank_count))
        for word in words:
            header.write(bytes((len(word),)) + word)
        header.write(adaptive)


def read_header(source, limit):
    magic, length, crc, count, bank_count = HEADER.unpack(read_exact(source, HEADER.size))
    if (magic != MAGIC or bank_count not in BANK_COUNTS
            or count > SHORT_SLOTS + 256 * bank_count):
        raise ValueError("invalid TWD9 header")
    if not length <= limit <= MAX_OUTPUT:
        raise ValueError("TWD9 output limit exceeded")
    words = []
    seen = set()
    for index in range(count):
        size = read_exact(source, 1)[0]
        if not (3 if index < SHORT_SLOTS else 4) <= size <= 32:
            raise ValueError("invalid TWD9 word length")
        word = read_exact(source, size)
        if not WORD.fullmatch(word) or word in seen:
            raise ValueError("invalid or duplicate TWD9 word")
        words.append(word)
        seen.add(word)
    adaptive = read_exact(source, 64 + bank_count)
    if len(set(adaptive)) != len(adaptive) or EXCLUDED.intersection(adaptive):
        raise ValueError("invalid TWD9 palette")
    return length, crc, words, EXPANDED_BYTES + adaptive[:64], adaptive[64:]


def restore(source, output, length, expected_crc, words, palette, prefixes):
    escaped = palette + prefixes
    pattern = re.compile(rb"[" + re.escape(escaped + MARKER) + b"]")
    short = {byte: index for index, byte in enumerate(palette)}
    banks = {byte: SHORT_SLOTS + 256 * index for index, byte in enumerate(prefixes)}
    pending = b""
    crc = 0
    for block in blocks(source):
        data = pending + block
        pending = b""
        restored = bytearray()
        start = 0
        while match := pattern.search(data, start):
            marker = match.start()
            restored.extend(data[start:marker])
            byte = data[marker]
            start = marker + 1
            if byte in short:
                index = short[byte]
            else:
                if start == len(data):
                    pending = data[marker:]
                    break
                suffix = data[start]
                start += 1
                if byte == 255:
                    if suffix == 255:
                        restored.append(255)
                    elif suffix < len(escaped):
                        restored.append(escaped[suffix])
                    else:
                        raise ValueError("invalid TWD9 literal escape")
                    continue
                index = banks[byte] + suffix
            if index >= len(words):
                raise ValueError("invalid TWD9 dictionary index")
            restored.extend(words[index])
        restored.extend(data[start:])
        length -= len(restored)
        if length < 0:
            raise ValueError("TWD9 output exceeds the declared length")
        crc = zlib.crc32(restored, crc)
        output.write(restored)
    if pending or length or crc != expected_crc:
        raise ValueError("TWD9 output length or checksum mismatch")


def decode(codec, artifact, limit, output):
    with artifact.open("rb") as source:
        if artifact.stat().st_size > MAX_WRAPPER:
            raise ValueError("TWD9 artifact limit exceeded")
        length, crc, words, palette, prefixes = read_header(source, limit)
        offset = source.tell()
    command = [str(codec), "decode-variable-order", str(artifact), "-",
               "--max-output", str(min(2 * length, MAX_OUTPUT)), "--offset", str(offset)]
    with subprocess.Popen(command, stdout=subprocess.PIPE) as child:
        try:
            restore(child.stdout, output, length, crc, words, palette, prefixes)
        except (OSError, ValueError):
            child.kill()
            raise
        if child.wait():
            raise ValueError("embedded TK32 decoder failed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    pack = modes.add_parser("prepare")
    pack.add_argument("input", type=Path)
    pack.add_argument("transformed", type=Path)
    pack.add_argument("header", type=Path)
    pack.add_argument("--banks", type=int, choices=BANK_COUNTS, required=True)
    unpack = modes.add_parser("decode")
    unpack.add_argument("codec", type=Path)
    unpack.add_argument("artifact", type=Path)
    unpack.add_argument("--max-output", type=int, required=True)
    args = parser.parse_args()
    try:
        if args.mode == "prepare":
            prepare(args.input, args.transformed, args.header, args.banks)
        else:
            decode(args.codec, args.artifact, args.max_output, sys.stdout.buffer)
    except (OSError, ValueError) as error:
        print(f"banked_dictionary: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
