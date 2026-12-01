"""Check TWD9 dictionary headers, bank indices and token boundaries."""

from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch
import zlib

import banked_dictionary as dictionary


class BankedDictionaryTests(unittest.TestCase):
    def test_round_trip_with_two_byte_words_and_literal_prefixes(self):
        words = [b"example" + bytes((65 + a, 65 + b))
                 for a in range(8) for b in range(26)]
        original = b" ".join(words * 10) + b" " + bytes(range(256))
        with TemporaryDirectory() as directory:
            paths = [Path(directory) / filename for filename in ("input", "raw", "header")]
            source, raw, header = paths
            source.write_bytes(original)
            dictionary.prepare(source, raw, header, 4)
            fields = dictionary.read_header(BytesIO(header.read_bytes()), len(original))
            self.assertGreater(len(fields[2]), dictionary.SHORT_SLOTS)
            restored = BytesIO()
            with raw.open("rb") as transformed:
                dictionary.restore(transformed, restored, *fields)
            self.assertEqual(restored.getvalue(), original)

    def test_prefix_spans_buffer_and_consumes_marker_suffix(self):
        palette = bytes(range(96))
        prefixes = bytes(range(96, 100))
        words = [b"word"] * 352
        tokens = b"\x01" * 3 + prefixes[:1] + b"\xff\xff\x60"
        plain = b"word" * 4 + prefixes[:1]
        output = BytesIO()
        with patch.object(dictionary, "blocks", return_value=iter((tokens[:4], tokens[4:]))):
            dictionary.restore(BytesIO(), output, len(plain), zlib.crc32(plain),
                               words, palette, prefixes)
        self.assertEqual(output.getvalue(), plain)

    def test_rejects_bad_indices_short_tokens_and_bad_checksum(self):
        for tokens, length, error in (
            (b"\x80\x00", 0, "dictionary index"),
            (b"\x80", 0, "checksum"),
            (b"\xff\xfe", 0, "literal escape"),
            (b"x", 1, "checksum"),
        ):
            with self.subTest(tokens=tokens), self.assertRaisesRegex(ValueError, error):
                dictionary.restore(BytesIO(tokens), BytesIO(), length, 0,
                                   [], bytes(range(96)), b"\x80")

    def test_rejects_malformed_header_count_and_palette(self):
        bad_count = dictionary.HEADER.pack(dictionary.MAGIC, 0, 0, 1121, 4)
        with self.assertRaisesRegex(ValueError, "invalid TWD9 header"):
            dictionary.read_header(BytesIO(bad_count), 0)
        header = dictionary.HEADER.pack(dictionary.MAGIC, 0, 0, 0, 4)
        with self.assertRaisesRegex(ValueError, "invalid TWD9 palette"):
            dictionary.read_header(BytesIO(header + b"\x80" * 68), 0)

    def test_reads_extended_bank_counts_with_the_same_palette_prefix(self):
        eligible = bytes(byte for byte in range(256) if byte not in dictionary.EXCLUDED)
        for banks in (32, 64):
            with self.subTest(banks=banks):
                header = dictionary.HEADER.pack(dictionary.MAGIC, 0, 0, 0, banks)
                _, _, _, palette, prefixes = dictionary.read_header(
                    BytesIO(header + eligible[:64 + banks]), 0
                )
                self.assertEqual(palette, dictionary.EXPANDED_BYTES + eligible[:64])
                self.assertEqual(prefixes, eligible[64:64 + banks])


if __name__ == "__main__":
    unittest.main()
