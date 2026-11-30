"""Check the raster scan order and wrapper block boundaries."""

import random
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import zlib

from byte_shuffle import BLOCK_BYTES, RASTER_COLUMNS, RASTER_STRIDE, raster_columns, transform_file


class RasterColumnsTest(unittest.TestCase):
    def test_scans_columns_with_a_partial_row(self):
        block = bytes(range(RASTER_STRIDE)) + b"\xff\xfe"
        expected = b"\x00\xff\x01\xfe" + bytes(range(2, RASTER_STRIDE))
        self.assertEqual(raster_columns(block, 400), expected)
        self.assertEqual(raster_columns(expected, 400, inverse=True), block)

    def test_round_trip_across_block_and_tile_boundaries(self):
        original = random.Random(54).randbytes(BLOCK_BYTES + RASTER_STRIDE + 1)
        with TemporaryDirectory() as directory:
            directory = Path(directory)
            source = directory / "source"
            source.write_bytes(original)
            for mode in RASTER_COLUMNS:
                with self.subTest(mode=mode):
                    encoded = directory / f"encoded-{mode}"
                    restored = directory / f"restored-{mode}"
                    crc = transform_file(source, encoded, mode)
                    expected = (
                        raster_columns(original[:BLOCK_BYTES], mode)
                        + raster_columns(original[BLOCK_BYTES:], mode)
                    )
                    self.assertEqual(encoded.read_bytes(), expected)
                    self.assertEqual(crc, zlib.crc32(original))
                    transform_file(encoded, restored, mode, inverse=True, expected_crc=crc)
                    self.assertEqual(restored.read_bytes(), original)


if __name__ == "__main__":
    unittest.main()
