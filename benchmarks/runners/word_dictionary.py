#!/usr/bin/env python3
"""Prepare and decode experimental word-dictionary artifacts around the TK32 codec."""

import argparse
from collections import Counter
from os import SEEK_END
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
ADAPTIVE_MAGIC = b"TWD6"
WIDE_MAGIC = b"TWD7"
LARGER_MAGIC = b"TWD8"
EXPANDED_BYTES = SHORT_BYTES + bytes(range(9)) + bytes(range(14, 25))
PALETTES = {
    MAGIC: b"", COMPACT_MAGIC: SHORT_BYTES,
    EXPANDED_MAGIC: EXPANDED_BYTES, ADAPTIVE_MAGIC: EXPANDED_BYTES,
    WIDE_MAGIC: EXPANDED_BYTES, LARGER_MAGIC: EXPANDED_BYTES,
}
ADAPTIVE_BYTES = {ADAPTIVE_MAGIC: 32, WIDE_MAGIC: 64, LARGER_MAGIC: 96}
EXCLUDED = set(EXPANDED_BYTES + MARKER + b" \t\n\v\f\r"
               + b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz")
HEADER = struct.Struct("<4sQIB")
WORD = re.compile(rb"[A-Za-z]+")


def blocks(source):
    while block := source.read(BLOCK_BYTES):
        yield block


def training_blocks(source, distributed, training_bytes=None):
    if training_bytes is None:
        training_bytes = TRAIN_BYTES
    budget = training_bytes // BLOCK_BYTES
    if distributed:
        size = source.seek(0, SEEK_END)
        count = (size + BLOCK_BYTES - 1) // BLOCK_BYTES
        if count > budget:
            for index in range(budget):
                block = index * (count - 1) // (budget - 1)
                source.seek(block * BLOCK_BYTES)
                yield source.read(BLOCK_BYTES)
            return
        source.seek(0)
    for _ in range(budget):
        block = source.read(BLOCK_BYTES)
        if not block:
            break
        yield block


def read_exact(source, length):
    data = source.read(length)
    if len(data) != length:
        raise ValueError("truncated TWD2 header")
    return data


def short_slot_count(magic):
    return len(PALETTES[magic]) + ADAPTIVE_BYTES.get(magic, 0)


def read_palette(source, magic):
    fixed = PALETTES[magic]
    count = ADAPTIVE_BYTES.get(magic, 0)
    if not count:
        return fixed
    extra = read_exact(source, count)
    if len(set(extra)) != count or EXCLUDED.intersection(extra):
        raise ValueError("invalid adaptive palette")
    return fixed + extra


def choose_words(counts, short_slots, entry_limit=255):
    short = []
    if short_slots:
        short = sorted(
            counts, key=lambda word: (-counts[word] * (len(word) - 1), word)
        )[:short_slots]
    already_selected = set(short)
    remaining = (word for word in counts if len(word) >= 4 and word not in already_selected)
    long = sorted(remaining, key=lambda word: (-counts[word] * (len(word) - 2), word))
    return short + long[:entry_limit - len(short)]


def promote_frequent_words(words, counts, short_slots):
    ranked = sorted(words, key=lambda word: (len(word) != 3, -counts[word], word))
    short = set(ranked[:short_slots])
    return [word for word in words if word in short] + [
        word for word in words if word not in short
    ]


def optimize_dictionary(words, counts, short_slots):
    entry_limit = len(words)
    if not 0 < short_slots < entry_limit:
        return words
    long_slots = entry_limit - short_slots
    short_score = {word: count * (len(word) - 1) - len(word) - 1
                   for word, count in counts.items()}
    long_score = {word: short_score[word] - counts[word]
                  for word in counts if len(word) >= 4}
    short_rank = lambda word: (-short_score[word], word)
    long_rank = lambda word: (-long_score[word], word)
    pool = set(sorted(short_score, key=short_rank)[:entry_limit])
    pool.update(sorted(long_score, key=long_rank)[:entry_limit])
    ordered = sorted(pool, key=lambda word: (len(word) != 3, -counts[word], word))
    best_score = float("-inf")
    best_words = words
    for split in range(short_slots, len(ordered) - long_slots + 1):
        short = sorted(ordered[:split], key=short_rank)[:short_slots]
        long = sorted((word for word in ordered[split:] if word in long_score),
                      key=long_rank)[:long_slots]
        if len(long) != long_slots:
            continue
        score = sum(short_score[word] for word in short) + sum(long_score[word] for word in long)
        if score > best_score:
            best_score = score
            best_words = short + long
    return best_words


def prepare(input_path, transformed_path, header_path, *, block_coverage=False,
            compact=False, short_words=False, expanded=False, entry_limit=255, adaptive=False, distributed=False, palette96=False,
            training_bytes=TRAIN_BYTES, slot_assignment="savings", palette128=False):
    if expanded or adaptive or palette96 or palette128:
        compact = short_words = True
    magic = MAGIC
    if compact:
        magic = COMPACT_MAGIC
    if expanded:
        magic = EXPANDED_MAGIC
    if adaptive:
        magic = ADAPTIVE_MAGIC
    if palette96:
        magic = WIDE_MAGIC
    if palette128:
        magic = LARGER_MAGIC
    extra_count = ADAPTIVE_BYTES.get(magic, 0)
    palette = PALETTES[magic]
    if short_words and not compact:
        raise ValueError("--three-letter-words requires --short-codes")
    if not max(1, short_slot_count(magic)) <= entry_limit <= 255:
        raise ValueError("dictionary entry limit outside the supported range")
    if training_bytes not in (TRAIN_BYTES, 2 * TRAIN_BYTES):
        raise ValueError("training budget must be 8 MiB or 16 MiB")
    if slot_assignment != "savings" and magic != WIDE_MAGIC:
        raise ValueError("experimental slot assignment requires --adaptive-palette-96")
    minimum = 3 if short_words else 4
    with input_path.open("rb") as source:
        counts = Counter()
        frequencies = Counter() if extra_count else None
        for block in training_blocks(source, distributed, training_bytes):
            if frequencies is not None:
                frequencies.update(block)
            words = (word for word in WORD.findall(block) if minimum <= len(word) <= 32)
            counts.update(set(words) if block_coverage else words)
        if frequencies is not None:
            chosen = sorted((byte for byte in range(256) if byte not in EXCLUDED),
                            key=lambda byte: (frequencies[byte], byte))
            palette += bytes(chosen[:extra_count])
        words = choose_words(counts, len(palette) if short_words else 0, entry_limit)
        if slot_assignment == "frequency":
            words = promote_frequent_words(words, counts, len(palette))
        elif slot_assignment == "joint":
            words = optimize_dictionary(words, counts, len(palette))
        codes = {word: bytes((255, index)) for index, word in enumerate(words)}
        if palette:
            tokens = re.compile(rb"[A-Za-z]+|[" + re.escape(palette + MARKER) + b"]")
            codes.update({word: bytes((code,)) for word, code in zip(words, palette)})
            codes.update({bytes((code,)): bytes((255, index)) for index, code in enumerate(palette)})
            codes[MARKER] = MARKER * 2
        source.seek(0)
        crc = 0
        length = 0
        with transformed_path.open("xb") as transformed:
            for block in blocks(source):
                length += len(block)
                if length > MAX_OUTPUT:
                    raise ValueError("TWD2 input limit exceeded")
                crc = zlib.crc32(block, crc)
                if compact:
                    transformed.write(tokens.sub(lambda match: codes.get(match[0], match[0]), block))
                else:
                    escaped = block.replace(MARKER, MARKER * 2)
                    transformed.write(WORD.sub(lambda match: codes.get(match[0], match[0]), escaped))
    with header_path.open("xb") as header:
        header.write(HEADER.pack(magic, length, crc, len(words)))
        for word in words:
            header.write(bytes((len(word),)))
            header.write(word)
        if extra_count:
            header.write(palette[-extra_count:])


def read_header(source, limit, *, magic=MAGIC):
    actual_magic, length, crc, count = HEADER.unpack(read_exact(source, HEADER.size))
    if actual_magic != magic:
        raise ValueError("invalid TWD2 magic")
    if not 0 <= length <= limit <= MAX_OUTPUT:
        raise ValueError("TWD2 output limit exceeded")
    words = []
    for index in range(count):
        word_length = read_exact(source, 1)[0]
        minimum = 3 if index < short_slot_count(magic) else 4
        if not minimum <= word_length <= 32:
            raise ValueError("invalid TWD2 word length")
        word = read_exact(source, word_length)
        if not WORD.fullmatch(word) or word in words:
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
        palette = read_palette(source, magic)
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
    forward.add_argument("--entry-limit", type=int, default=255)
    forward.add_argument("--adaptive-palette", action="store_true")
    forward.add_argument("--adaptive-palette-96", action="store_true")
    forward.add_argument("--adaptive-palette-128", action="store_true")
    forward.add_argument("--distributed-training", action="store_true")
    forward.add_argument("--training-mib", choices=(8, 16), type=int, default=8)
    forward.add_argument("--slot-assignment", choices=("savings", "frequency", "joint"),
                         default="savings")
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
                    entry_limit=args.entry_limit, adaptive=args.adaptive_palette,
                    distributed=args.distributed_training,
                    palette96=args.adaptive_palette_96, training_bytes=args.training_mib << 20,
                    slot_assignment=args.slot_assignment, palette128=args.adaptive_palette_128)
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
