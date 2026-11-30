#!/usr/bin/env python3
"""Measure delayed markup state against frozen exact-byte controls."""

import argparse
from pathlib import Path

import numpy as np

from delayed_markup_tensor import CLASSES, INPUT_BYTES, loss, normalize, window


def observations(path):
    raw, state, digest = window(path)
    contexts = (state, CLASSES[raw[7:-2]], raw[8:-1], raw[9:])
    shape = (3, 4, 256, 256)
    counts = np.bincount(
        np.ravel_multi_index(contexts, shape), minlength=np.prod(shape),
    ).reshape(shape)
    return counts, digest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("train", type=Path)
    parser.add_argument("test", type=Path, nargs="+")
    args = parser.parse_args()

    train, train_digest = observations(args.train)
    bigram = normalize(train.sum(axis=(0, 1)) + 0.5)
    delayed_bigram = normalize(train.sum(axis=1) + 16 * bigram)
    recent = normalize(train.sum(axis=0) + 16 * bigram)
    delayed_recent = normalize(train + 16 * recent)
    print("file\ttrain_sha256\tinput_sha256\tinput_bytes\tevents\tbigram_bits\t"
          "delayed_bigram_bits\trecent_bits\tdelayed_recent_bits")
    for path in args.test:
        counts, digest = observations(path)
        scores = (
            loss(counts.sum(axis=(0, 1)), bigram),
            loss(counts.sum(axis=1), delayed_bigram),
            loss(counts.sum(axis=0), recent),
            loss(counts, delayed_recent),
        )
        print(path.name, train_digest, digest, INPUT_BYTES, counts.sum(),
              *(f"{score:.6f}" for score in scores), sep="\t")


if __name__ == "__main__":
    main()
