"""Test the experimental word dictionary stream transform."""

from io import BytesIO
from itertools import permutations
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch
import zlib

import word_dictionary as dictionary


class WordDictionaryTests(unittest.TestCase):
    def test_distributed_training_samples_aligned_blocks_and_tail(self):
        data = b"aaaabbbbccccddddeeeef"
        with patch.multiple(dictionary, BLOCK_BYTES=4, TRAIN_BYTES=16):
            self.assertEqual(list(dictionary.training_blocks(BytesIO(data), False)),
                             [b"aaaa", b"bbbb", b"cccc", b"dddd"])
            self.assertEqual(list(dictionary.training_blocks(BytesIO(data), True)),
                             [b"aaaa", b"bbbb", b"dddd", b"f"])
            self.assertEqual(list(dictionary.training_blocks(BytesIO(data), True, 24)),
                             [b"aaaa", b"bbbb", b"cccc", b"dddd", b"eeee", b"f"])
            self.assertEqual(list(dictionary.training_blocks(BytesIO(b"aaaa!"), True)),
                             [b"aaaa", b"!"])

    def test_transform_restores_case_tokens_and_literal_markers(self):
        original = b"Example example example; punctuation \xff stays \xff\xff."
        with TemporaryDirectory() as directory:
            path = Path(directory)
            source, transformed, header = (path / name for name in ("source", "raw", "header"))
            source.write_bytes(original)
            dictionary.prepare(source, transformed, header)
            with header.open("rb") as encoded_header:
                length, crc, words = dictionary.read_header(encoded_header, len(original))
            output = BytesIO()
            with transformed.open("rb") as encoded:
                dictionary.restore(encoded, output, length, crc, words)
            self.assertEqual(output.getvalue(), original)

    def test_token_can_cross_buffer_boundary(self):
        prefix = b"." * (dictionary.BLOCK_BYTES - 1)
        plain = prefix + b"example"
        output = BytesIO()
        dictionary.restore(
            BytesIO(prefix + b"\xff\x00"), output, len(plain), zlib.crc32(plain), [b"example"]
        )
        self.assertEqual(output.getvalue(), plain)

    def test_short_codes_escape_every_reserved_byte(self):
        original = b"example example " + dictionary.SHORT_BYTES + b"\xff"
        with TemporaryDirectory() as directory:
            path = Path(directory)
            source, raw, header = (path / name for name in ("source", "raw", "header"))
            source.write_bytes(original)
            dictionary.prepare(source, raw, header, compact=True)
            expected = b"\xc0 \xc0 " + b"".join(
                bytes((255, index)) for index in range(len(dictionary.SHORT_BYTES))
            ) + b"\xff\xff"
            self.assertEqual(raw.read_bytes(), expected)
            with header.open("rb") as encoded_header:
                length, crc, words = dictionary.read_header(
                    encoded_header, len(original), magic=dictionary.COMPACT_MAGIC
                )
            output = BytesIO()
            dictionary.restore(BytesIO(expected), output, length, crc, words, compact=True)
            self.assertEqual(output.getvalue(), original)

    def test_short_stream_handles_escape_on_buffer_boundary(self):
        prefix = b"." * (dictionary.BLOCK_BYTES - 1)
        input_bytes = prefix + b"\xc0nonce"
        output = BytesIO()
        dictionary.restore(
            BytesIO(prefix + b"\xff\x00\xc0"),
            output, len(input_bytes), zlib.crc32(input_bytes), [b"nonce"], compact=True,
        )
        self.assertEqual(output.getvalue(), input_bytes)

    def test_short_stream_rejects_missing_word(self):
        with self.assertRaisesRegex(ValueError, "short dictionary index"):
            dictionary.restore(BytesIO(b"\xc0"), BytesIO(), 1, 0, [], compact=True)

    def test_expanded_palette_restores_controls_and_short_words(self):
        palette = dictionary.EXPANDED_BYTES
        words = [b"tag"] * len(palette)
        tokens = palette + b"".join(bytes((255, index)) for index in range(len(palette)))
        expected = b"tag" * len(palette) + palette
        output = BytesIO()
        dictionary.restore(BytesIO(tokens), output, len(expected), zlib.crc32(expected),
                           words, compact=True, palette=palette)
        self.assertEqual(output.getvalue(), expected)

    def test_dictionary_budget_preserves_the_expanded_short_slots(self):
        counts = {bytes((65 + a, 65 + b, 90, 90)): 100 - a
                  for a in range(4) for b in range(26)}
        full = dictionary.choose_words(counts, len(dictionary.EXPANDED_BYTES))
        limited = dictionary.choose_words(counts, len(dictionary.EXPANDED_BYTES), 96)
        self.assertEqual(limited, full[:96])
        self.assertEqual(len(limited), 96)

    def test_frequency_assignment_preserves_membership_and_short_only_words(self):
        words = [b"lengthy", b"tag", b"quick", b"often"]
        counts = dict(zip(words, (20, 1, 21, 22)))
        self.assertEqual(dictionary.promote_frequent_words(words, counts, 2),
                         [b"tag", b"often", b"lengthy", b"quick"])

    def test_joint_assignment_matches_exhaustive_search(self):
        counts = {b"one": 40, b"two": 30, b"many": 24, b"often": 20,
                  b"example": 16, b"frequent": 15, b"placeholder": 2}

        def score(words, short_slots):
            return sum(counts[word] * (len(word) - (1 if index < short_slots else 2))
                       - (len(word) + 1) for index, word in enumerate(words))

        for short_slots in range(1, 4):
            baseline = dictionary.choose_words(counts, short_slots, 4)
            actual = dictionary.optimize_dictionary(baseline, counts, short_slots)
            scores = (score(words, short_slots) for words in permutations(counts, 4)
                      if all(len(word) >= 4 for word in words[short_slots:]))
            with self.subTest(short_slots=short_slots):
                self.assertEqual(len(actual), 4)
                self.assertEqual(len(set(actual)), 4)
                self.assertTrue(all(len(word) >= 4 for word in actual[short_slots:]))
                self.assertEqual(score(actual, short_slots), max(scores))

    def test_adaptive_palette_rejects_duplicate_reserved_and_missing_bytes(self):
        extra = bytes(byte for byte in range(256) if byte not in dictionary.EXCLUDED)[:32]
        self.assertEqual(dictionary.read_palette(BytesIO(extra), dictionary.ADAPTIVE_MAGIC),
                         dictionary.EXPANDED_BYTES + extra)
        for invalid in (extra[:-1], extra[:-1] + extra[:1], extra[:-1] + b"\xff"):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                dictionary.read_palette(BytesIO(invalid), dictionary.ADAPTIVE_MAGIC)

    def test_wide_palette_retains_the_twd6_extent_rule(self):
        extra = bytes(byte for byte in range(256) if byte not in dictionary.EXCLUDED)[:64]
        self.assertEqual(dictionary.read_palette(BytesIO(extra), dictionary.WIDE_MAGIC),
                         dictionary.EXPANDED_BYTES + extra)
        with self.assertRaisesRegex(ValueError, "truncated"):
            dictionary.read_palette(BytesIO(extra[:32]), dictionary.WIDE_MAGIC)
        self.assertEqual(dictionary.read_palette(BytesIO(extra), dictionary.ADAPTIVE_MAGIC),
                         dictionary.EXPANDED_BYTES + extra[:32])

    def test_adaptive_prepare_and_restore(self):
        original = b"example the example " + bytes(range(256))
        with TemporaryDirectory() as directory:
            path = Path(directory)
            source, raw, header = (path / name for name in ("source", "raw", "header"))
            source.write_bytes(original)
            dictionary.prepare(source, raw, header, adaptive=True)
            with header.open("rb") as encoded_header:
                length, crc, words = dictionary.read_header(
                    encoded_header, len(original), magic=dictionary.ADAPTIVE_MAGIC
                )
                palette = dictionary.read_palette(encoded_header, dictionary.ADAPTIVE_MAGIC)
                self.assertEqual(encoded_header.read(), b"")
            output = BytesIO()
            dictionary.restore(BytesIO(raw.read_bytes()), output, length, crc, words,
                               compact=True, palette=palette)
            self.assertEqual(output.getvalue(), original)

    def test_128_slot_palette_restores_high_indices_and_literal_escapes(self):
        extra = bytes(byte for byte in range(256) if byte not in dictionary.EXCLUDED)[:96]
        palette = dictionary.read_palette(BytesIO(extra), dictionary.LARGER_MAGIC)
        self.assertEqual(len(palette), 128)
        with self.assertRaisesRegex(ValueError, "truncated"):
            dictionary.read_palette(BytesIO(extra[:-1]), dictionary.LARGER_MAGIC)
        words = [b"tag"] * 128 + [b"example"]
        plain = b"tag" + palette[-1:] + b"example\xff"
        tokens = palette[-1:] + b"\xff\x7f\xff\x80\xff\xff"
        output = BytesIO()
        dictionary.restore(BytesIO(tokens), output, len(plain), zlib.crc32(plain),
                           words, compact=True, palette=palette)
        self.assertEqual(output.getvalue(), plain)

    def test_three_letter_entries_require_a_compact_short_slot(self):
        prefix = dictionary.HEADER.pack(dictionary.COMPACT_MAGIC, 0, 0, 1)
        self.assertEqual(dictionary.read_header(
            BytesIO(prefix + b"\x03the"), 0, magic=dictionary.COMPACT_MAGIC
        )[2], [b"the"])
        prefix = dictionary.HEADER.pack(dictionary.MAGIC, 0, 0, 1)
        with self.assertRaisesRegex(ValueError, "word length"):
            dictionary.read_header(BytesIO(prefix + b"\x03the"), 0)
        entries = b"".join(bytes((4,)) + bytes((65 + index,)) * 4
                          for index in range(len(dictionary.SHORT_BYTES)))
        prefix = dictionary.HEADER.pack(
            dictionary.COMPACT_MAGIC, 0, 0, len(dictionary.SHORT_BYTES) + 1
        )
        with self.assertRaisesRegex(ValueError, "word length"):
            dictionary.read_header(BytesIO(prefix + entries + b"\x03the"), 0,
                                   magic=dictionary.COMPACT_MAGIC)

    def test_rejects_invalid_extent_token_and_checksum(self):
        cases = [
            (b"\xff", 1, 0, "truncated"),
            (b"\xff\x01", 1, 0, "dictionary index"),
            (b"\xff\x00", 1, 0, "declared length"),
            (b"x", 1, 0, "checksum"),
        ]
        for raw, length, crc, message in cases:
            with self.subTest(raw=raw, message=message):
                with self.assertRaisesRegex(ValueError, message):
                    dictionary.restore(BytesIO(raw), BytesIO(), length, crc, [b"example"])

    def test_rejects_invalid_header(self):
        base = dictionary.HEADER.pack(dictionary.MAGIC, 10, 0, 1)
        with self.assertRaisesRegex(ValueError, "output limit"):
            dictionary.read_header(BytesIO(base), 9)
        with self.assertRaisesRegex(ValueError, "truncated"):
            dictionary.read_header(BytesIO(base + b"\x04ab"), 10)
        with self.assertRaisesRegex(ValueError, "invalid"):
            dictionary.read_header(BytesIO(base + b"\x04ab.c"), 10)

    def test_select_compares_complete_files_and_prefers_plain_on_tie(self):
        with TemporaryDirectory() as directory:
            plain = Path(directory) / "plain"
            wrapped = Path(directory) / "wrapped"
            plain.write_bytes(b"abc")
            for contents, expected in [(b"ab", wrapped), (b"abc", plain), (b"abcd", plain)]:
                wrapped.write_bytes(contents)
                self.assertEqual(dictionary.select(plain, wrapped), expected)


if __name__ == "__main__":
    unittest.main()
