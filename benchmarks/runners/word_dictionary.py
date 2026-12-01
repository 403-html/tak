#!/usr/bin/env python3
"""Prepare and decode experimental word-dictionary artifacts around the TK32 codec."""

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
COMPACT_MAGIC = b"TWD3"
SHORT_BYTES = bytes((0xC0, 0xC1, *range(0xF5, 0xFF)))
EXPANDED_MAGIC = b"TWD4"
SPACED_MAGIC = b"TWD5"
EXPANDED_BYTES = SHORT_BYTES + bytes(range(9)) + bytes(range(14, 25))
PALETTES = {
    MAGIC: b"", COMPACT_MAGIC: SHORT_BYTES,
    EXPANDED_MAGIC: EXPANDED_BYTES, SPACED_MAGIC: EXPANDED_BYTES,
}
HEADER = struct.Struct("<4sQIB")
WORD = re.compile(rb"[A-Za-z]+")
SPACED_WORD = re.compile(rb"[A-Za-z]+ ?")


def blocks(source):
    while block := source.read(BLOCK_BYTES):
        yield block


def read_exact(source, length):
    data = source.read(length)
    if len(data) != length:
        raise ValueError("truncated TWD2 header")
    return data


def choose_words(counts, short_slots, spaced_counts=None):
    short = []
    if short_slots:
        short_counts = counts if spaced_counts is None else spaced_counts
        short = sorted(short_counts,
                       key=lambda word: (-short_counts[word] * (len(word) - 1), word))[:short_slots]
    if spaced_counts is not None:
        if len(short) < short_slots:
            return short
        counts = counts.copy()
        for entry in short:
            counts[entry[:-1]] -= spaced_counts[entry]
    already_selected = set(short)
    remaining = (word for word, count in counts.items()
                 if count > 0 and len(word) >= 4 and word not in already_selected)
    long = sorted(remaining, key=lambda word: (-counts[word] * (len(word) - 2), word))
    return short + long[:255 - len(short)]


def prepare(input_path, transformed_path, header_path, *, block_coverage=False,
            compact=False, short_words=False, expanded=False, spaced=False):
    if expanded or spaced:
        compact = short_words = True
    magic = MAGIC
    if compact:
        magic = COMPACT_MAGIC
    if expanded:
        magic = EXPANDED_MAGIC
    if spaced:
        magic = SPACED_MAGIC
    palette = PALETTES[magic]
    if short_words and not compact:
        raise ValueError("--three-letter-words requires --short-codes")
    minimum = 3 if short_words else 4
    with input_path.open("rb") as source:
        counts = Counter()
        spaced_counts = Counter() if spaced else None
        for _ in range(TRAIN_BYTES // BLOCK_BYTES):
            block = source.read(BLOCK_BYTES)
            if not block:
                break
            if spaced:
                bare_words = []
                for token in SPACED_WORD.findall(block):
                    word = token.removesuffix(b" ")
                    if 3 <= len(word) <= 32:
                        bare_words.append(word)
                        if len(token) != len(word) and len(token) <= 32:
                            spaced_counts[token] += 1
                counts.update(bare_words)
            else:
                words = (word for word in WORD.findall(block) if minimum <= len(word) <= 32)
                counts.update(set(words) if block_coverage else words)
        words = choose_words(counts, len(palette) if short_words else 0, spaced_counts)
        codes = {word: bytes((255, index)) for index, word in enumerate(words)}
        if palette:
            pattern = SPACED_WORD.pattern if spaced else WORD.pattern
            tokens = re.compile(pattern + b"|[" + re.escape(palette + MARKER) + b"]")
            codes.update({word: bytes((code,)) for word, code in zip(words, palette)})
            codes.update({bytes((code,)): bytes((255, index)) for index, code in enumerate(palette)})
            codes[MARKER] = MARKER * 2
        def substitute(match):
            token = match[0]
            code = codes.get(token)
            if code is not None:
                return code
            if spaced and token.endswith(b" "):
                bare = token[:-1]
                return codes.get(bare, bare) + b" "
            return token

        source.seek(0)
        crc = 0
        length = 0
        with transformed_path.open("xb") as transformed:
            for block in blocks(source):
                length += len(block)
                if length > MAX_OUTPUT:
                    raise ValueError("TWD2 input limit exceeded")
                crc = zlib.crc32(block, crc)
                if spaced:
                    transformed.write(tokens.sub(substitute, block))
                elif compact:
                    transformed.write(tokens.sub(lambda match: codes.get(match[0], match[0]), block))
                else:
                    escaped = block.replace(MARKER, MARKER * 2)
                    transformed.write(WORD.sub(lambda match: codes.get(match[0], match[0]), escaped))
    with header_path.open("xb") as header:
        header.write(HEADER.pack(magic, length, crc, len(words)))
        for word in words:
            header.write(bytes((len(word),)))
            header.write(word)


def read_header(source, limit, *, magic=MAGIC):
    actual_magic, length, crc, count = HEADER.unpack(read_exact(source, HEADER.size))
    if actual_magic != magic:
        raise ValueError("invalid TWD2 magic")
    if not 0 <= length <= limit <= MAX_OUTPUT:
        raise ValueError("TWD2 output limit exceeded")
    words = []
    for index in range(count):
        word_length = read_exact(source, 1)[0]
        short_slot = index < len(PALETTES[magic])
        spaced_entry = magic == SPACED_MAGIC and short_slot
        minimum = 3 if short_slot and not spaced_entry else 4
        if not minimum <= word_length <= 32:
            raise ValueError("invalid TWD2 word length")
        word = read_exact(source, word_length)
        letters = word[:-1] if spaced_entry and word.endswith(b" ") else word
        if (spaced_entry and letters == word) or not WORD.fullmatch(letters) or word in words:
            raise ValueError("invalid or duplicate TWD2 word")
        words.append(word)
    return length, crc, words


def restore(source, output, length, expected_crc, words, *, compact=False, palette=SHORT_BYTES):
    if compact:
        markers = re.compile(b"[" + re.escape(palette + MARKER) + b"]")
        indices = {code: index for index, code in enumerate(palette)}
    crc = 0
    pending_marker = b""
    for block in blocks(source):
        data = pending_marker + block
        pending_marker = b""
        restored = bytearray()
        start = 0
        while start < len(data):
            if compact:
                match = markers.search(data, start)
                marker = match.start() if match else -1
            else:
                marker = data.find(MARKER, start)
            if marker == -1:
                break
            restored.extend(data[start:marker])
            if compact and data[marker] != 255:
                index = indices[data[marker]]
                if index >= len(words):
                    raise ValueError("invalid short dictionary index")
                restored.extend(words[index])
                start = marker + 1
                continue
            if marker + 1 == len(data):
                pending_marker = MARKER
                start = len(data)
                break
            code = data[marker + 1]
            if code == 255:
                restored.extend(MARKER)
            elif compact and code < len(palette):
                restored.append(palette[code])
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
        magic = read_exact(source, len(MAGIC))
        if magic not in PALETTES:
            raise ValueError("invalid word dictionary magic")
        source.seek(0)
        length, crc, words = read_header(source, limit, magic=magic)
        palette = PALETTES[magic]
        maximum = min(2 * length, MAX_OUTPUT)
        if scratch is None:
            decode_payload(codec, artifact, maximum, output, length, crc, words,
                           offset=source.tell(), palette=palette)
        else:
            with TemporaryDirectory(dir=scratch) as directory:
                inner = Path(directory) / "payload.tk32"
                with inner.open("xb") as payload:
                    copyfileobj(source, payload, BLOCK_BYTES)
                decode_payload(codec, inner, maximum, output, length, crc, words, palette=palette)


def decode_payload(codec, artifact, maximum, output, length, crc, words, *, offset=None, palette=b""):
    command = [str(codec), "decode-variable-order", str(artifact), "-", "--max-output", str(maximum)]
    if offset is not None:
        command.extend(("--offset", str(offset)))
    with subprocess.Popen(command, stdout=subprocess.PIPE) as child:
        try:
            restore(child.stdout, output, length, crc, words, compact=bool(palette), palette=palette)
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
    forward.add_argument("--short-codes", action="store_true")
    forward.add_argument("--three-letter-words", action="store_true")
    forward.add_argument("--expanded-palette", action="store_true")
    forward.add_argument("--spaced-words", action="store_true")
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
            prepare(args.input, args.transformed, args.header,
                    block_coverage=args.block_coverage, compact=args.short_codes,
                    short_words=args.three_letter_words, expanded=args.expanded_palette,
                    spaced=args.spaced_words)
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
