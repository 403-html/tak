#!/usr/bin/env python3
"""Score RFC 0058's frozen classical and tensor predictors on 1 MiB inputs."""

import argparse
from hashlib import sha256
from pathlib import Path
from time import perf_counter

import numpy as np

INPUT_BYTES = 1 << 20
MODES = (3, 4, 4, 4, 4)
RANK = 2

CLASSES = np.full(256, 3, dtype=np.uint8)
for symbols, category in (
    (b"\t\n\v\f\r ", 0),
    (b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz", 1),
    (b"""<>=/"&;'""", 2),
):
    CLASSES[list(symbols)] = category


def window(path):
    with path.open("rb") as stream:
        data = stream.read(INPUT_BYTES)
    if len(data) != INPUT_BYTES:
        raise ValueError(f"need a complete 1 MiB window from {path}")
    raw = np.frombuffer(data, dtype=np.uint8)
    markers = np.where(raw == ord("<"), 1, np.where(raw == ord(">"), 2, 0))
    latest = np.maximum.accumulate(np.where(markers, np.arange(1, len(raw) + 1), 0))
    return raw, np.r_[0, markers][latest[:-9]], sha256(data).hexdigest()


def observations(path):
    raw, state, digest = window(path)
    classes = CLASSES[raw]
    target = classes[9:]
    contexts = (state, classes[5:-4], classes[7:-2], classes[8:-1], target)
    joint = np.bincount(np.ravel_multi_index(contexts, MODES), minlength=np.prod(MODES))
    bigram = np.bincount(raw[8:-1].astype(np.int64) * 4 + target, minlength=256 * 4)
    return joint.reshape(MODES), bigram.reshape(256, 4), digest


def normalize(values):
    return values / values.sum(axis=-1, keepdims=True)


def contract(weights, factors, coordinates):
    scores = np.broadcast_to(weights[:, None], (RANK, coordinates.shape[1])).copy()
    for factor, indices in zip(factors, coordinates, strict=True):
        scores *= factor[:, indices]
    return scores


def fit(counts, coordinates):
    rng = np.random.default_rng(58)
    weights = np.full(RANK, 1 / RANK)
    factors = [normalize(rng.uniform(0.5, 1.5, (RANK, size))) for size in MODES]
    for _ in range(100):
        scores = contract(weights, factors, coordinates)
        assigned = scores / scores.sum(axis=0) * counts.ravel()
        weights = normalize(assigned.sum(axis=1) + 0.5)
        factors = [
            normalize(np.array([
                np.bincount(indices, weights=row, minlength=size) + 0.5
                for row in assigned
            ]))
            for indices, size in zip(coordinates, MODES, strict=True)
        ]
    return weights, factors


def quantize(values):
    return np.rint(255 * values).clip(1, 255).astype(np.uint64)


def loss(counts, probabilities):
    return -float(np.sum(counts * np.log2(probabilities)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("train", type=Path)
    parser.add_argument("test", type=Path, nargs="+")
    args = parser.parse_args()

    train, exact_bigram, train_hash = observations(args.train)
    previous_class = normalize(train.sum(axis=(0, 1, 2)) + 0.5)
    recent = normalize(train.sum(axis=0) + 8 * previous_class)
    full = normalize(train + 16 * recent)
    coordinates = np.indices(MODES).reshape(len(MODES), -1)
    start = perf_counter()
    weights, factors = fit(train, coordinates)
    fit_seconds = perf_counter() - start
    floating = normalize(contract(weights, factors, coordinates).sum(axis=0).reshape(MODES))
    quantized_weights = quantize(weights)
    quantized_factors = list(map(quantize, factors))
    model_bytes = quantized_weights.size + sum(factor.size for factor in quantized_factors)
    start = perf_counter()
    integer_scores = contract(quantized_weights, quantized_factors, coordinates).sum(axis=0)
    integer_seconds = perf_counter() - start
    integer = normalize(integer_scores.reshape(MODES))

    columns = (
        "file train_sha256 input_sha256 input_bytes events bigram_bits recent_bits "
        "delayed_bits float_tensor_bits integer_tensor_bits factor_bytes fit_seconds "
        "integer_table_seconds"
    )
    print(columns.replace(" ", "\t"))
    for path in args.test:
        counts, bigrams, digest = observations(path)
        print(
            path.name, train_hash, digest, INPUT_BYTES, counts.sum(),
            f"{loss(bigrams, normalize(exact_bigram + 0.5)):.6f}",
            f"{loss(counts, recent):.6f}", f"{loss(counts, full):.6f}",
            f"{loss(counts, floating):.6f}", f"{loss(counts, integer):.6f}",
            model_bytes, f"{fit_seconds:.9f}", f"{integer_seconds:.9f}", sep="\t",
        )


if __name__ == "__main__":
    main()
