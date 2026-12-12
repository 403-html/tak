"""RFC 0160 dispatch and framing checks."""

from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock

import block_runs


class Dispatch(unittest.TestCase):
    def choose(self, data):
        stream = BytesIO(data)
        source = Mock()
        source.open.return_value = stream
        return block_runs.select_profile(source)

    def test_periodic_rows_without_name_or_extension(self):
        rows = bytes((i * 137 + i * i) % 256 for i in range(83))
        self.assertEqual(self.choose(rows * 500), b"RBC1")
        self.assertEqual(self.choose(rows * 100), b"LMJ2")

    def test_flat_input_has_no_relative_advantage(self):
        self.assertEqual(self.choose(bytes(100000)), b"LMJ2")
        self.assertEqual(self.choose(b""), b"LMJ2")

    def test_dispatch_is_never_an_artifact_id(self):
        self.assertNotIn(b"AUTO", block_runs.BLOCK_SIZES)
        with TemporaryDirectory() as directory:
            root = Path(directory)
            for magic, marker in [(b"AUTO", 1), (b"RBC1", 2)]:
                artifact = root / "input"
                artifact.write_bytes(
                    block_runs.HEADER.pack(magic, 2)
                    + block_runs.BLOCK.pack(2, marker, 1, 0)
                    + b"x"
                )
                with self.assertRaises(ValueError):
                    block_runs.decode(None, None, artifact, root / magic.decode(), root, 2)


if __name__ == "__main__":
    unittest.main()
