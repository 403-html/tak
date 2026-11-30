"""Test the experimental word dictionary stream transform."""

from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import zlib

import word_dictionary as dictionary


class WordDictionaryTests(unittest.TestCase):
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
