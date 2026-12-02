#!/usr/bin/env python3
"""Score a fixed-point tensor-train estimate of the first TBR4 rank bit."""

import argparse
import csv
import ctypes
import hashlib
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

import numpy as np

from block_runs import load, read_exact

MIB = 1 << 20
CONTEXT_SHAPE = (64, 64, 16)
MODELS = ("tbr4", "short", "dense", "tensor")
OFFSETS = (124999680, 624951296)


def trace(library, runner, input_path, offset, length, scratch):
    with input_path.open("rb") as source:
        source.seek(offset)
        data = bytearray(read_exact(source, length))
    source_hash = hashlib.sha256(data).hexdigest()
    sorted_data = (ctypes.c_uint8 * length).from_buffer(data)
    workspace = (ctypes.c_int32 * length)()
    primary = library.libsais_bwt(sorted_data, sorted_data, workspace, length, 0, None)
    if not 1 <= primary <= length:
        raise ValueError("BWT failed")
    raw = scratch / "sort"
    events = scratch / "events"
    raw.write_bytes(data)
    del sorted_data, data, workspace
    subprocess.run([runner, "trace-rank", raw, events], check=True)
    words = np.fromfile(events, dtype="<u4")
    raw.unlink()
    events.unlink()
    return source_hash, words


def contexts(words):
    front = words & 63
    older = (words >> 6) & 63
    state = (words >> 12) & 15
    bit = words >> 28
    return front, older, state, bit


def histogram(words):
    front, older, state, bit = contexts(words)
    indices = ((front * 64 + older) * 16 + state) * 2 + bit
    return np.bincount(indices, minlength=64 * 64 * 16 * 2).reshape(*CONTEXT_SHAPE, 2)


def fit_tensor(residual):
    left, scales, right = np.linalg.svd(residual.reshape(64, -1), full_matrices=False)
    first = left[:, :4]
    tail = scales[:4, None] * right[:4, :]
    left, scales, right = np.linalg.svd(tail.reshape(4 * 64, -1), full_matrices=False)
    second = left[:, :4].reshape(4, 64, 4)
    third = scales[:4, None] * right[:4, :]
    return first, second, third


def quantize(values, scale):
    rounded = np.rint(values * scale)
    if np.any(np.abs(rounded) > 32767):
        raise ValueError("tensor core outside the signed Q format")
    return rounded.astype("<i2")


def models(counts, residual_only):
    flat = counts.sum(axis=1)
    short = (flat[..., 0] + 0.5) / (flat.sum(axis=-1) + 1)
    dense = (counts[..., 0] + 32 * short[:, None, :]) / (counts.sum(axis=-1) + 32)
    cores = fit_tensor(dense - short[:, None, :])
    if residual_only:
        compact = tuple(np.clip(np.rint(core * scale), -127, 127).astype(np.int8)
                        for core, scale in zip(cores, (127, 127, 16)))
        first, second, third = (core.astype(np.int64) for core in compact)
        products = np.einsum("xa,ayb,bs->xys", first, second, third, optimize=True) * 4096
        correction = np.sign(products) * (np.abs(products) // 516128)
        short_q = np.clip(np.rint(short * 4096), 1, 4095).astype("<u2")
        dense_delta = np.trunc((dense - short[:, None, :]) * 2048).astype(np.int64)
        return (short_q, dense_delta, correction), b"".join(core.tobytes() for core in compact)
    qfirst, qsecond, qthird = (quantize(core, scale)
                              for core, scale in zip(cores, (2048, 2048, 256)))
    residual = np.einsum("xa,ayb,bs->xys", qfirst.astype(np.int64),
                         qsecond.astype(np.int64), qthird.astype(np.int64), optimize=True)
    correction = np.sign(residual) * (np.abs(residual) // 262144)
    short_q = np.clip(np.rint(short * 4096), 1, 4095).astype("<u2")
    dense_q = np.clip(np.rint(dense * 4096), 1, 4095).astype("<u2")
    tensor_q = np.clip(short_q[:, None, :] + correction, 1, 4095)
    parameters = b"".join(table.tobytes() for table in (short_q, qfirst, qsecond, qthird))
    return (short_q, dense_q, tensor_q), parameters


def score(words, tables, residual_only):
    totals = np.zeros(len(MODELS))
    short, dense, tensor = tables
    for start in range(0, len(words), 1 << 20):
        chunk = words[start:start + (1 << 20)]
        front, older, state, bit = contexts(chunk)
        base = (chunk >> 16) & 4095
        longer = (dense[front, older, state], tensor[front, older, state])
        if residual_only:
            longer = tuple(np.clip(base + delta, 1, 4095) for delta in longer)
        else:
            longer = tuple((base + estimate) // 2 for estimate in longer)
        choices = (base, (base + short[front, state]) // 2, *longer)
        for index, probability in enumerate(choices):
            observed = np.where(bit, 4096 - probability, probability)
            totals[index] += np.sum(12 - np.log2(observed))
    return totals


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("libsais", type=Path)
    parser.add_argument("runner", type=Path)
    parser.add_argument("enwik9", type=Path)
    parser.add_argument("calgary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--residual-only", type=Path, metavar="SILESIA")
    parser.add_argument("--parameters", type=Path)
    args = parser.parse_args()
    library = load(args.libsais)
    runner = args.runner.resolve()
    files = sorted(path for path in args.calgary.iterdir() if path.is_file())
    if len(files) != 18:
        raise ValueError("expected 18 Calgary files")
    offsets = OFFSETS if args.residual_only is None else (249954304, 749993984)
    cases = [("enwik9", str(offset), args.enwik9, offset, 16 * MIB) for offset in offsets]
    cases += [("calgary", path.name, path, 0, path.stat().st_size) for path in files]
    if args.residual_only is not None:
        for name in ("reymont", "samba", "xml"):
            path = args.residual_only / name
            cases.append(("silesia", name, path, 0, path.stat().st_size))
    with TemporaryDirectory(dir="/dev/shm") as directory, args.output.open("x", newline="") as out:
        scratch = Path(directory)
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(("corpus", "input", "input_bytes", "input_sha256", "events",
                         *[f"{mode}_bits" for mode in MODELS], "tensor_parameter_bytes"))
        source_hash, words = trace(library, runner, args.enwik9, 0, 32 * MIB, scratch)
        tables, parameters = models(histogram(words), args.residual_only is not None)
        overhead = len(parameters)
        if args.parameters is not None:
            with args.parameters.open("xb") as model:
                model.write(parameters)
        writer.writerow(("train", "enwik9-0", 32 * MIB, source_hash, len(words),
                         *("",) * len(MODELS), overhead))
        del words
        for corpus, label, input_path, offset, length in cases:
            source_hash, events = trace(library, runner, input_path, offset, length, scratch)
            writer.writerow((corpus, label, length, source_hash, len(events),
                             *(f"{value:.6f}" for value in score(events, tables, args.residual_only is not None)), overhead))
            out.flush()


if __name__ == "__main__":
    main()
