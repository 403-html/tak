"""Small multi-piece tests with the actual standalone Rust executables."""

import os
import random
import subprocess
from pathlib import Path
import tempfile
import unittest
import zlib
from unittest.mock import patch

import wide_runs as wide


@unittest.skipUnless(os.getenv("TAK_SORT") and os.getenv("TAK_MODEL"),
                     "Set TAK_SORT and TAK_MODEL to the standalone binaries")
class WideRuns(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.src = self.root / "source"
        self.art = self.root / "stream"
        self.out = self.root / "out"
        self.tools = (os.environ["TAK_MODEL"], os.environ["TAK_SORT"])

    def decode(self, limit):
        wide.wide_decode(*self.tools, self.art, self.out, self.root, limit)

    def test_dictionary_bounds_and_integrity(self):
        data = (b"ab " * 256 + b"Z" * 49 + b"?" + b"xy " * 256 + b"ab")
        self.src.write_bytes(data)
        wide.wide_encode(*self.tools, self.src, self.art, self.root, b"DH01")
        original = self.art.read_bytes()
        self.assertEqual(original[:4], b"DH01")
        self.assertEqual(original[16], 2)
        self.decode(len(data))
        self.assertEqual(self.out.read_bytes(), data)
        self.out.unlink()
        for bad, limit in [
            (original, len(data) - 1),
            (original[:20], len(data)),
            (original + b"x", len(data)),
            (original[:21] + original[17:18] + original[22:], len(data)),
            (original[:18] + b"\x31" + original[19:], len(data)),
            (original[:19] + b"!" + original[20:], len(data)),
            (original[:12] + bytes([original[12] ^ 1]) + original[13:], len(data)),
            (original[:25] + b"DH01" + original[29:], len(data)),
        ]:
            with self.subTest(limit=limit), tempfile.TemporaryDirectory() as tmp:
                self.art.write_bytes(bad)
                with self.assertRaises((ValueError, subprocess.CalledProcessError)):
                    wide.wide_decode(*self.tools, self.art, self.out, Path(tmp), limit)
                self.assertFalse(self.out.exists())

    @patch.dict(os.environ, TAK_WIDE_SPLIT="1")
    @patch.object(wide, "SPLIT_THRESHOLD", 0)
    def test_dictionary_batch_edges(self):
        # ab and bC collide in the RFC 0289 lookup. A token crosses
        # the 64 KiB input boundary and a spelling crosses the output batch.
        data = b"!" * 65535 + b"ab bC " * 256 + b"ab" + b"x" * 65536
        self.src.write_bytes(data)
        wide.wide_encode(*self.tools, self.src, self.art, self.root, b"DH01")
        header = self.art.read_bytes()[:25]
        self.assertEqual(header[12:16], zlib.crc32(data).to_bytes(4, "little"))
        self.assertEqual(header[16:], b"\x02\x00\x02ab\x01\x02bC")
        self.decode(len(data))
        self.assertEqual(self.out.read_bytes(), data)

    @patch.dict(os.environ, TAK_WIDE_SPLIT="1")
    @patch.object(wide, "SPLIT_THRESHOLD", 0)
    def test_recycled_integrity_and_output_ownership(self):
        data = b"token " * 12000
        self.src.write_bytes(data)
        wide.wide_encode(*self.tools, self.src, self.art, self.root, b"DH01")
        original = self.art.read_bytes()
        self.assertEqual(original[16], 1)
        # Header 17 + one seven-byte entry, then 16 bytes to inner CRC.
        for offset in (12, 40):
            bad = bytearray(original)
            bad[offset] ^= 1
            self.art.write_bytes(bad)
            with tempfile.TemporaryDirectory() as tmp:
                with self.assertRaises(subprocess.CalledProcessError):
                    wide.wide_decode(*self.tools, self.art, self.out, Path(tmp), len(data))
            self.assertFalse(self.out.exists())
            self.assertEqual(self.art.read_bytes(), bad)
        self.art.write_bytes(original)
        self.out.write_bytes(b"keep")
        with self.assertRaises(FileExistsError):
            self.decode(len(data))
        self.assertEqual(self.out.read_bytes(), b"keep")

    @patch.dict(os.environ, TAK_WIDE_SPLIT="1")
    @patch.object(wide, "SPLIT_THRESHOLD", 0)
    @patch.object(wide, "PIECE", 2048)
    def test_direct_token_pieces(self):
        data = b"token " * 3100
        self.src.write_bytes(data)
        wide.wide_encode(*self.tools, self.src, self.art, self.root, b"DH01")
        original = self.art.read_bytes()
        for workers in (1, 2):
            with tempfile.TemporaryDirectory() as tmp:
                scratch = Path(tmp)
                self.art.unlink()
                with patch.dict(os.environ, TAK_WIDE_SPLIT="0"):
                    wide.wide_encode(*self.tools, self.src, self.art, scratch, b"DH01")
                self.assertEqual(self.art.read_bytes(), original)
                self.art.unlink()
                wide.wide_encode(*self.tools, self.src, self.art, scratch, b"DH01", workers)
                self.assertEqual(self.src.read_bytes(), data)
                self.assertEqual(self.art.read_bytes(), original)
            wide.wide_decode(*self.tools, self.art, self.out, self.root,
                             len(data), workers=workers)
            self.assertEqual(self.out.read_bytes(), data)
            self.assertEqual(self.art.read_bytes(), original)
            self.out.unlink()
        self.out.write_bytes(b"existing")
        with self.assertRaises(FileExistsError):
            self.decode(len(data))
        self.assertEqual(self.out.read_bytes(), b"existing")
        self.out.unlink()
        # One entry, one nested header. Shorten the first code to one byte.
        start = 24 + wide.base.HEADER.size + wide.INFO.size
        first, = wide.SIZE.unpack_from(original, start)
        short = original[:start] + wide.SIZE.pack(1) + original[start + 4:start + 5]
        bad_crc = original[:12] + bytes([original[12] ^ 1]) + original[13:]
        for damaged in (original[:-1], original + b"x", bad_crc,
                        short + original[start + 4 + first:]):
            self.art.write_bytes(damaged)
            with tempfile.TemporaryDirectory() as tmp:
                with self.assertRaises((ValueError, subprocess.CalledProcessError)):
                    wide.wide_decode(*self.tools, self.art, self.out, Path(tmp),
                                     len(data), workers=2)
            self.assertFalse(self.out.exists())

    def test_invalid_fragment_plan(self):
        self.src.write_bytes(b"ab " * 256)
        subprocess.run([self.tools[0], "token-encode", self.src,
                        self.out, self.art], check=True)
        n = self.out.stat().st_size
        crc = zlib.crc32(self.out.read_bytes())
        plan = self.root / "ranges"
        for ranges in (b"", b"x", wide.INFO.pack(0, 0), wide.INFO.pack(1, n),
                       wide.INFO.pack(0, n - 1), wide.INFO.pack(0, n) * 2):
            plan.write_bytes(ranges)
            for mode in ("token-join", "token-inplace"):
                proc = subprocess.run([self.tools[0], mode, self.art, self.out,
                                       plan, "768", str(n), str(crc)], stdout=subprocess.DEVNULL)
                self.assertNotEqual(proc.returncode, 0)

    def test_overlapping_move(self):
        # The second half moves right by one byte across several copy buffers.
        raw = bytes(range(1, 255)) * 1024 + b"!"
        n = len(raw)
        body = raw[1:] + raw[:1]
        plan = self.root / "ranges"
        self.art.write_bytes(b"DH01" + n.to_bytes(8, "little")
                             + wide.SIZE.pack(zlib.crc32(raw)) + b"\x01\x00\x02ab")
        args = [self.tools[0], "token-inplace", self.art, self.out,
                plan, str(n), str(n), str(zlib.crc32(raw))]
        self.out.write_bytes(body)
        for offset in (0, n, 2**32 - 1):
            plan.write_bytes(wide.INFO.pack(offset, 1) + wide.INFO.pack(0, n - 1))
            self.assertNotEqual(subprocess.run(args).returncode, 0)
            self.assertEqual(self.out.read_bytes(), body)
        plan.write_bytes(wide.INFO.pack(n - 1, 1) + wide.INFO.pack(0, n - 1))
        subprocess.run(args, check=True)
        self.assertEqual(self.out.read_bytes(), raw)
        # A code in the prefix would expand into the unread suffix.
        self.out.write_bytes(body[:-1] + b"\x00")
        self.assertNotEqual(subprocess.run(args).returncode, 0)
        self.assertEqual(self.out.stat().st_size, n)

    def test_split_inverse(self):
        # More cuts than lanes, unequal fragment lengths and a partial chunk.
        data = random.Random(291).randbytes(17 * 65536 + 9)
        self.src.write_bytes(data)
        sorter = self.tools[1]
        primary = subprocess.check_output(
            [sorter, "sort", self.src, self.art], text=True).strip()
        scratch = self.root / "fragments"
        subprocess.run([sorter, "inverse-split", self.art, self.out, primary, scratch],
                       check=True)
        self.assertEqual(self.out.read_bytes(), data)
        self.assertFalse(scratch.exists())

    def test_split_inverse_cycles(self):
        # On an all-zero column, the primary row must be the last row.
        # An earlier primary leaves disconnected rows, including a cut.
        scratch = self.root / "fragments"
        for n in (65536, 65537, 131072):
            self.src.write_bytes(bytes(n))
            for primary in (n, 65535, n - 1):
                proc = subprocess.run([self.tools[1], "inverse-split", self.src,
                                       self.out, str(primary), scratch])
                self.assertEqual(proc.returncode == 0, primary == n)
                if primary == n:
                    self.assertEqual(self.out.read_bytes(), bytes(n))
                self.assertFalse(scratch.exists())
                self.out.unlink()

    def test_dictionary_fallback(self):
        data = bytes(range(256)) + b"ab " * 256
        self.src.write_bytes(data)
        wide.wide_encode(*self.tools, self.src, self.art, self.root, b"DH01")
        self.assertEqual(self.art.read_bytes()[:4], b"RMG1")
        self.decode(len(data))
        self.assertEqual(self.out.read_bytes(), data)

    @patch.object(wide, "GLOBAL_BLOCK", 317)
    @patch.object(wide, "BLOCK", 317)
    @patch.object(wide, "PIECE", 80)
    def test_pieces_blocks_and_boundaries(self):
        for method in wide.METHODS:
            for n in (0, 1, 80, 81, 317, 318, 700):
                with self.subTest(method=method, length=n):
                    data = bytes((i * 13 + i // 7) % 256 for i in range(n))
                    self.src.write_bytes(data)
                    wide.wide_encode(*self.tools, self.src, self.art, self.root, method)
                    self.decode(n)
                    self.assertEqual(self.out.read_bytes(), data)
                    self.art.unlink()
                    self.out.unlink()

    @patch.object(wide, "GLOBAL_BLOCK", 319)
    @patch.object(wide, "PIECE", 80)
    def test_parallel_stream_compatibility(self):
        for size in (1, 80, 81, 161, 319, 720):
            data = bytes((i * 13 + i // 7) % 256 for i in range(size))
            self.src.write_bytes(data)
            for workers in (1, 2):
                wide.wide_encode(*self.tools, self.src, self.art, self.root,
                                 b"RMG1", workers=workers)
                if workers == 1:
                    serial = self.art.read_bytes()
                else:
                    self.assertEqual(self.art.read_bytes(), serial)
                wide.wide_decode(*self.tools, self.art, self.out, self.root,
                                 size, workers=3 - workers)
                self.assertEqual(self.out.read_bytes(), data)
                self.art.unlink()
                self.out.unlink()

    @patch.object(wide, "PIECE", 80)
    def test_parallel_rejects_bad_second_piece(self):
        self.src.write_bytes(bytes(range(241)))
        wide.wide_encode(*self.tools, self.src, self.art, self.root, b"RMG1")
        stream = self.art.read_bytes()
        first = wide.base.HEADER.size + wide.INFO.size
        second = first + wide.SIZE.size + wide.SIZE.unpack_from(stream, first)[0]
        for damaged in (stream[:second + 2], stream[:second] + wide.SIZE.pack(169),
                        stream[:second + 4], stream[:second] + wide.SIZE.pack(0)):
            self.art.write_bytes(damaged)
            with tempfile.TemporaryDirectory() as d, self.assertRaises(ValueError):
                wide.wide_decode(*self.tools, self.art, self.out, Path(d), 241, workers=2)
            self.assertEqual(self.out.read_bytes(), b"")
            self.out.unlink()

    def test_rejects_unknown_worker_count(self):
        self.src.write_bytes(b"one")
        for workers in (0, 3):
            with tempfile.TemporaryDirectory() as d, self.assertRaises(ValueError):
                wide.wide_encode(*self.tools, self.src, self.art, Path(d), b"RMG1",
                                 workers=workers)
            self.art.unlink()

    def test_rejection_before_emitting_bad_block(self):
        for magic in (b"LMJ3", b"RMA1", b"RMG1"):
            with self.subTest(method=magic):
                self.check_invalid_block(magic)
                self.art.unlink()

    def check_invalid_block(self, magic):
        self.src.write_bytes(b"banana")
        wide.wide_encode(*self.tools, self.src, self.art, self.root, magic)
        stream = self.art.read_bytes()
        for offset in (0, 4, 12, 16, 20):
            damaged = bytearray(stream)
            damaged[offset] ^= 128
            self.art.write_bytes(damaged)
            with self.assertRaises(ValueError):
                self.decode(6)
            self.assertEqual(self.out.read_bytes(), b"")
            self.out.unlink()
            for name in ("block", "sorted", "code", "piece"):
                (self.root / name).unlink(missing_ok=True)
        for data, limit in [(stream[:-1], 6), (stream, 5), (stream + b"x", 6)]:
            self.art.write_bytes(data)
            with self.assertRaises(ValueError):
                self.decode(limit)
            self.out.unlink()
            for name in ("block", "sorted", "code", "piece"):
                (self.root / name).unlink(missing_ok=True)


class PrefixSelection(unittest.TestCase):
    def test_rank_split_selection(self):
        path = Path("anonymous")
        for size, method in [(1 << 20, b"PFX1"), (200_000_000, b"LMJ2"),
                             (200_000_001, b"RSJ3")]:
            with patch.object(Path, "stat") as stat, patch.object(
                wide.base, "select_profile", return_value=b"LMJ2"
            ):
                stat.return_value.st_size = size
                self.assertEqual(wide.select(path, b"AUTO5"), method)
        with patch.object(wide.base, "select_profile", return_value=b"RBC1"):
            self.assertEqual(wide.select(path, b"AUTO5"), b"RBC1")

    def test_global_selection(self):
        path = Path("anonymous")
        for size, method in [(500_000_000, b"RSJ3"), (500_000_001, b"RSJ4")]:
            with patch.object(Path, "stat") as stat, patch.object(
                wide.base, "select_profile", return_value=b"LMJ2"
            ):
                stat.return_value.st_size = size
                self.assertEqual(wide.select(path, b"AUTO6"), method)
                expected = b"RMA1" if method == b"RSJ4" else method
                self.assertEqual(wide.select(path, b"AUTO7"), expected)
                expected = b"RMG1" if method == b"RSJ4" else method
                self.assertEqual(wide.select(path, b"AUTO8"), expected)
                self.assertEqual(wide.select(path, b"AUTO5"), b"RSJ3")

    def test_limit_and_raster_precedence(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "anonymous"
            for length, method in [(1 << 20, b"PFX1"), ((1 << 20) + 1, b"LMJ2"),
                                   (1_000_000_000, b"LMJ3")]:
                with patch.object(Path, "stat") as stat, patch.object(
                    wide.base, "select_profile", return_value=b"LMJ2"
                ):
                    stat.return_value.st_size = length
                    self.assertEqual(wide.select(path, b"AUTO4"), method)
            path.write_bytes(bytes(range(197)) * 300)
            self.assertEqual(wide.select(path, b"AUTO4"), b"RBC1")
            self.assertNotIn(b"AUTO4", wide.base.BLOCK_SIZES)


class WrappedSelection(unittest.TestCase):
    def test_record_prefix(self):
        same = b"2026-01-01: foo\n"
        self.assertFalse(wide.record_text(same * 63))
        self.assertTrue(wide.record_text(same * 64))
        self.assertTrue(wide.record_text(same * 64 + b"\xe2\x82"))
        self.assertFalse(wide.record_text(same * 64 + b"\xe2x"))
        self.assertFalse(wide.record_text(same * 64 + b"\0"))
        self.assertFalse(wide.record_text(b"ordinary words\n" * 100))
        unique = [f"{i:04d} a;b;c;d;e\n".encode() for i in range(64)]
        plain = [row.replace(b";", b"-") for row in unique]
        self.assertTrue(wide.record_text(b"".join(unique[:48] + plain[48:])))
        self.assertFalse(wide.record_text(b"".join(unique[:47] + plain[47:])))
        self.assertTrue(wide.record_text(same * 48 + b"".join(plain[:16])))
        self.assertFalse(wide.record_text(same * 47 + b"".join(plain[:17])))

    def test_single_delimiter(self):
        for sep in (b";", b"\t"):
            lines = [f"{i:04d} ordinary words here\n".encode() for i in range(100)]
            for count in (89, 90):
                sample = b"".join(row.replace(b" ", sep, 1) if i < count else row
                                  for i, row in enumerate(lines))
                self.assertFalse(wide.record_text(sample))
                self.assertEqual(wide.record_text(sample, True), count == 90)
                self.assertFalse(wide.record_text(sample + b"\0", True))

    def test_record_cutoffs(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory) / "arbitrary"
            for n in ((256 << 10) - 1, 256 << 10, 4 << 20, (4 << 20) + 1):
                with p.open("wb") as stream:
                    stream.write(b"2026-01-01: foo\n" * 4096)
                    stream.truncate(n)
                expected = b"RF18" if 256 << 10 <= n <= 4 << 20 else wide.select(p, b"BF11")
                self.assertEqual(wide.select(p, b"RL18"), expected)
            p.write_bytes(b"a;b\n" * 300000)
            self.assertEqual(wide.select(p, b"RL18"), b"QD12")

    def test_medium_selection(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory) / "data"
            for length in (1 << 20, (1 << 20) + 1, 4 << 20, (4 << 20) + 1,
                           8 << 20, (8 << 20) + 1):
                p.write_bytes((b"abcd" * (1 + length // 4))[:length])
                expected = b"QD12" if 1 << 20 < length <= 8 << 20 else wide.select(p, b"EX12")
                self.assertEqual(wide.select(p, b"MC12"), expected)
                self.assertEqual(wide.select(p, b"BF11"), expected)
            p.write_bytes(b"abcd" * 300000 + b"e")
            self.assertNotEqual(wide.select(p, b"MC12"), b"QD12")
            p.write_bytes(b"abcd" * 300000)
            with p.open("r+b") as output:
                output.write(b"a" * 65536)
            self.assertEqual(wide.select(p, b"MC12"), b"MS12")
            p.write_bytes(b"hello world" * 100000)
            self.assertEqual(wide.select(p, b"MC12"), b"MF12")
            self.assertEqual(wide.select(p, b"BF11"), b"SF11")
            p.write_bytes(b"\x7fELF\x02\x01" + bytes(12) + b"\x3e\x00" + b"hello world" * 100000)
            self.assertEqual(wide.select(p, b"MC12"), b"CT12")
            self.assertEqual(wide.select(p, b"BF11"), b"CT12")

    def test_four_symbol_probes(self):
        from io import BytesIO
        for counts, expected in (((8192, 24576, 8192, 24576), True),
                                 ((8191, 24576, 8193, 24576), False),
                                 ((8192, 24577, 8192, 24575), False)):
            sample = b"".join(bytes([i]) * n for i, n in enumerate(counts))
            self.assertEqual(wide.balanced_four(BytesIO(b""), sample), expected)
            self.assertFalse(wide.balanced_four(BytesIO(b"x"), sample))

    def test_call_selection(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory) / "arbitrary"
            header = bytearray(b"\x7fELF\x02\x01" + bytes(12) + b"\x3e\x00")
            for i in (0, 4, 5, 18, 19):
                invalid = header.copy()
                invalid[i] ^= 1
                p.write_bytes(invalid)
                self.assertEqual(wide.select(p, b"EX12"), wide.select(p, b"MIX12"))
            for length in (19, 20, 8 << 20, (8 << 20) + 1):
                with p.open("wb") as stream:
                    stream.write(header)
                    stream.truncate(length)
                expected = b"CT12" if 20 <= length <= 8 << 20 else wide.select(p, b"MIX12")
                self.assertEqual(wide.select(p, b"EX12"), expected)

    def test_mixed_selection(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory) / "data"
            for width in (56, 57):
                p.write_bytes(bytes(range(width)) * 600)
                self.assertEqual(wide.base.raster_stride(p), width)
                self.assertEqual(wide.select(p, b"MIX12"), b"MS12" if width == 56 else b"RBC1")
                self.assertEqual(wide.select(p, b"FAST12"), b"RBC1")
            for n in (1 << 20, (1 << 20) + 1, 1 << 22, (1 << 22) + 1, 10**9):
                with p.open("wb") as stream:
                    stream.truncate(n)
                expected = b"MS12" if 1 << 20 < n <= 1 << 22 else wide.select(p, b"FAST12")
                self.assertEqual(wide.select(p, b"MIX12"), expected)


    def test_lag_selection(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory) / "anonymous"
            for lag, expected in [(0, b"LG32"), (56, b"MS12"), (57, b"RBC1")]:
                with patch.object(wide.base, "raster_stride", return_value=lag):
                    p.write_bytes(b"x" * (1 << 20))
                    self.assertEqual(wide.select(p, b"AUTO11"), expected)
                    self.assertEqual(wide.select(p, b"LAG32"), b"RBC1" if lag else b"LG32")
                    p.write_bytes(b"x" * ((1 << 20) + 1))
                    self.assertEqual(wide.select(p, b"AUTO11"), wide.select(p, b"AUTO10"))
            p.write_bytes((b"x" * 50 + b"\n") * 64)
            self.assertEqual(wide.select(p, b"AUTO11"), b"FLW1")

    def test_field_limit(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory) / "anonymous"
            with patch.object(wide.base, "select_profile", return_value=b"LMJ2"):
                for size, method in ((1 << 20, b"FLD1"), ((1 << 20) + 1, b"LMJ2")):
                    p.write_bytes(b"x" * size)
                    self.assertEqual(wide.select(p, b"AUTO10"), method)
            self.assertNotIn(b"AUTO10", wide.base.BLOCK_SIZES)

    def test_line_gate(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory) / "anonymous"
            line = b"x" * 50 + b"\n"
            with patch.object(wide.base, "select_profile", return_value=b"LMJ2"):
                for data, method in [(line * 63, b"PFX1"),
                                     (line * 32 + b"\n" * 32, b"PWR1"),
                                     (line * 31 + b"\n" * 33, b"PFX1"),
                                     (line * 64 + b"x" * (1 << 20), b"LMJ2")]:
                    p.write_bytes(data)
                    self.assertEqual(wide.select(p, b"AUTO9"), method)
                    cal = {b"PFX1": b"FC12", b"PWR1": b"FW12"}
                    self.assertEqual(wide.select(p, b"FAST12"), cal.get(method, method))
                    lean = {b"PFX1": b"LA12", b"PWR1": b"LW12"}
                    self.assertEqual(wide.select(p, b"LEAN12"), lean.get(method, method))
                    fields = {b"PFX1": b"FLD1", b"PWR1": b"FLW1"}
                    self.assertEqual(wide.select(p, b"AUTO10"), fields.get(method, method))
            with patch.object(wide.base, "select_profile", return_value=b"RBC1"):
                self.assertEqual(wide.select(p, b"AUTO9"), b"RBC1")
                self.assertEqual(wide.select(p, b"AUTO10"), b"RBC1")
                self.assertEqual(wide.select(p, b"LEAN12"), b"RBC1")
                self.assertEqual(wide.select(p, b"FAST12"), b"RBC1")

    @unittest.skipUnless(os.getenv("TAK_MODEL"), "Specify TAK_MODEL")
    def test_direct_integrity(self):
        for method in (b"LG32", b"RF18", b"SF11", b"QD12", b"MF12", b"CT12", b"MS12", b"FC12", b"FW12", b"LA12", b"LW12", b"PWR1", b"FLD1", b"FLW1"):
            with self.subTest(method=method):
                self.check_direct_integrity(method)

    def check_direct_integrity(self, method):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            src, art, out = (root / n for n in ("in", "stream", "out"))
            src.write_bytes(b"abcd" * 200 if method == b"QD12" else b"one two\nthree \n" * 50)
            params = None, os.environ["TAK_MODEL"]
            wide.base.encode(*params, src, art, root, method)
            data = art.read_bytes()
            size = src.stat().st_size
            wide.base.decode(*params, art, out, root, size)
            self.assertEqual(out.read_bytes(), src.read_bytes())
            for offset in (0, 12, 16, 20, 24, 28):
                out.unlink()
                bad = bytearray(data)
                bad[offset] ^= 128
                art.write_bytes(bad)
                with tempfile.TemporaryDirectory() as scratch, self.assertRaises((ValueError, subprocess.CalledProcessError)):
                    wide.base.decode(*params, art, out, Path(scratch), size)
                self.assertEqual(out.stat().st_size, 0)
            for stream, cap in [(data[:-1], size), (data, size - 1), (data + b"x", size)]:
                out.unlink()
                art.write_bytes(stream)
                with self.assertRaises(ValueError):
                    wide.base.decode(*params, art, out, root, cap)
