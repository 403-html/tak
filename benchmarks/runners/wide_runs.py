"""RFC 0162. Research-only wide block sorting with bounded entropy pieces."""

import shutil
import struct
import subprocess
import sys
import zlib
from pathlib import Path
from tempfile import TemporaryDirectory

import block_runs as base

BLOCK = 500_000_000
GLOBAL_BLOCK = 1_000_000_000
PIECE = 125_000_000
INFO = struct.Struct("<II")
SIZE = struct.Struct("<I")
METHODS = {b"LMJ3": "LMJ2", b"LMP3": "LMP2", b"RSJ3": "RSJ1", b"RSJ4": "RSJ1",
           b"RMA1": "RMA0", b"RMG1": "RMG0"}


def transfer(src, dst, size):
    crc = 0
    while size:
        buf = base.read_exact(src, min(size, 1 << 20))
        if dst is not None:
            dst.write(buf)
        crc = zlib.crc32(buf, crc)
        size -= len(buf)
    return crc


def regular_lines(source):
    """RFC 0180. Count only complete lines in the prefix."""
    with source.open("rb") as stream:
        sample = stream.read(65536)
    lines = sample.split(b"\n")[:-1]
    if len(lines) < 64:
        return False
    widths = [0] * 121
    for line in lines:
        if len(line) <= 120:
            widths[len(line)] += 1
    return any(2 * sum(widths[w-9:w+1]) >= len(lines) for w in range(40, 121))


def select(source, option):
    if option == b"FAST12":
        method = select(source, b"LEAN12")
        return {b"LA12": b"FC12", b"LW12": b"FW12"}.get(method, method)
    if option == b"LEAN12":
        method = select(source, b"AUTO9")
        return {b"PFX1": b"LA12", b"PWR1": b"LW12"}.get(method, method)
    if option == b"AUTO10":
        method = select(source, b"AUTO9")
        return {b"PFX1": b"FLD1", b"PWR1": b"FLW1"}.get(method, method)
    if option == b"AUTO9":
        method = select(source, b"AUTO8")
        if method == b"PFX1" and regular_lines(source):
            return b"PWR1"
        return method
    if option == b"AUTO8":
        method = select(source, b"AUTO7")
        return b"RMG1" if method == b"RMA1" else method
    if option == b"AUTO7":
        method = select(source, b"AUTO6")
        return b"RMA1" if method == b"RSJ4" else method
    if option == b"AUTO6":
        method = select(source, b"AUTO5")
        if method == b"RSJ3" and source.stat().st_size > BLOCK:
            return b"RSJ4"
        return method
    if option not in (b"AUTO3", b"PROD3", b"AUTO4", b"AUTO5"):
        return option
    if base.select_profile(source) == b"RBC1":
        return b"RBC1"
    if option in (b"AUTO4", b"AUTO5"):
        if source.stat().st_size <= base.BLOCK_SIZES[b"PFX1"]:
            return b"PFX1"
        if option == b"AUTO5" and source.stat().st_size > 200_000_000:
            return b"RSJ3"
        option = b"AUTO3"
    if source.stat().st_size <= 200_000_000:
        return b"LMJ2" if option == b"AUTO3" else b"LMP2"
    return b"LMJ3" if option == b"AUTO3" else b"LMP3"


def wide_encode(runner, sorter, source, target, scratch, magic):
    remain = source.stat().st_size
    if not 0 <= remain <= base.MAX_OUTPUT:
        raise ValueError("input too large")
    block, ordered, piece, code = [scratch / f for f in ("block", "sorted", "piece", "code")]
    with source.open("rb") as src, target.open("xb") as dst:
        dst.write(base.HEADER.pack(magic, remain))
        while remain:
            n = min(remain, GLOBAL_BLOCK if magic in (b"RSJ4", b"RMA1", b"RMG1") else BLOCK)
            with block.open("xb") as tmp:
                crc = transfer(src, tmp, n)
            primary = int(subprocess.check_output([sorter, "sort", block, ordered]))
            block.unlink()
            if not 1 <= primary <= n:
                raise ValueError("invalid sort index")
            dst.write(INFO.pack(primary, crc))
            with ordered.open("rb") as data:
                for start in range(0, n, PIECE):
                    size = min(n - start, PIECE)
                    with piece.open("xb") as tmp:
                        transfer(data, tmp, size)
                    subprocess.run([runner, "encode", piece, code, METHODS[magic]], check=True)
                    length = code.stat().st_size
                    if not 1 <= length <= 2 * size + 8:
                        raise ValueError("invalid encoded extent")
                    dst.write(SIZE.pack(length))
                    with code.open("rb") as tmp:
                        shutil.copyfileobj(tmp, dst)
                    piece.unlink()
                    code.unlink()
                if data.read(1):
                    raise ValueError("extra sorted bytes")
            ordered.unlink()
            remain -= n
        if src.read(1):
            raise ValueError("input grew")


def wide_decode(runner, sorter, source, target, scratch, limit):
    block, ordered, piece, code = [scratch / f for f in ("block", "sorted", "piece", "code")]
    with source.open("rb") as src, target.open("xb") as dst:
        magic, remain = base.HEADER.unpack(base.read_exact(src, base.HEADER.size))
        if magic not in METHODS or not remain <= limit <= base.MAX_OUTPUT:
            raise ValueError("invalid method or limit")
        while remain:
            n = min(remain, GLOBAL_BLOCK if magic in (b"RSJ4", b"RMA1", b"RMG1") else BLOCK)
            primary, crc = INFO.unpack(base.read_exact(src, INFO.size))
            if not 1 <= primary <= n:
                raise ValueError("invalid primary")
            with ordered.open("xb") as data:
                for start in range(0, n, PIECE):
                    size = min(n - start, PIECE)
                    length, = SIZE.unpack(base.read_exact(src, SIZE.size))
                    if not 1 <= length <= 2 * size + 8:
                        raise ValueError("invalid coded extent")
                    with code.open("xb") as tmp:
                        transfer(src, tmp, length)
                    subprocess.run([runner, "decode", code, piece, str(size), METHODS[magic]], check=True)
                    with piece.open("rb") as tmp:
                        transfer(tmp, data, size)
                        if tmp.read(1):
                            raise ValueError("excess output")
                    code.unlink()
                    piece.unlink()
            subprocess.run([sorter, "inverse", ordered, block, str(primary)], check=True)
            ordered.unlink()
            with block.open("rb") as tmp:
                if transfer(tmp, None, n) != crc or tmp.read(1):
                    raise ValueError("invalid restored block")
                tmp.seek(0)
                shutil.copyfileobj(tmp, dst)
            block.unlink()
            remain -= n
        if src.read(1):
            raise ValueError("trailing data")


def main():
    mode, shared, runner, sorter, src, dst, arg = sys.argv[1:]
    source, target = Path(src), Path(dst)
    with TemporaryDirectory() as directory:
        scratch = Path(directory)
        if mode == "encode":
            magic = select(source, arg.encode("ascii"))
            if magic in METHODS:
                wide_encode(runner, sorter, source, target, scratch, magic)
            else:
                base.encode(base.load(shared), runner, source, target, scratch, magic)
        elif mode == "decode":
            with source.open("rb") as stream:
                magic = base.read_exact(stream, 4)
            if magic in METHODS:
                wide_decode(runner, sorter, source, target, scratch, int(arg))
            else:
                base.decode(base.load(shared), runner, source, target, scratch, int(arg))
        else:
            raise ValueError("invalid operation")


if __name__ == "__main__":
    main()
