"""RFC 0162. Research-only wide block sorting with bounded entropy pieces."""

from collections import Counter, deque
import codecs
import string
import os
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
SPLIT_THRESHOLD = 500_000_000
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


def balanced_four(stream, sample):
    """RFC 0224. Check a bounded prefix before scanning the remaining alphabet."""
    alphabet = bytes(set(sample))
    if len(alphabet) != 4 or any(not 8192 <= sample.count(b) <= 24576 for b in alphabet):
        return False
    for _ in range(127):
        chunk = stream.read(65536)
        if not chunk:
            return True
        if chunk.translate(None, alphabet):
            return False
    return not stream.read(1)


def x86_elf(header):
    return header.startswith(b"\x7fELF\x02\x01") and header[18:20] == b"\x3e\x00"


def record_text(sample, delimited=False):
    """RFC 0231. Inspect at most the initial 64 KiB, ignoring the partial line."""
    if b"\0" in sample:
        return False
    try:
        # A partial multibyte character at the sample boundary is valid.
        codecs.utf_8_decode(sample, "strict", False)
    except UnicodeDecodeError:
        return False
    lines = sample.split(b"\n")[:-1]
    n = len(lines)
    if n < 64:
        return False
    # RFC 0232. Two-column records may have little other punctuation.
    if delimited and any(10 * sum(c in line for line in lines) >= 9 * n
                         for c in (b"\t", b";")):
        return True
    if 12 * sum(sample.count(c) for c in string.punctuation.encode("ascii")) < len(sample):
        return False
    prefixes = Counter(line[:4] for line in lines)
    if 5 * len(prefixes) <= n:
        return True
    if any(len(key) == 4 and 4 * count >= 3 * n for key, count in prefixes.items()):
        return True
    return any(4 * sum(line.count(c) >= 4 for line in lines) >= 3 * n
               for c in b"\t,;|")


def select(source, option):
    if option in (b"RL18", b"RD18"):
        if 256 << 10 <= source.stat().st_size <= 4 << 20:
            with source.open("rb") as stream:
                sample = stream.read(65536)
                if record_text(sample, option == b"RD18") and not balanced_four(stream, sample):
                    return b"RF18"
        return select(source, b"BF11")
    if option in (b"BF11", b"MC12"):
        size = source.stat().st_size
        if not (1 << 20 < size <= 8 << 20):
            return select(source, b"EX12")
        with source.open("rb") as stream:
            sample = stream.read(65536)
            if x86_elf(sample):
                return b"CT12"
            if balanced_four(stream, sample):
                return b"QD12"
        if size <= 4 << 20 and len(set(sample)) > 4:
            printable = sum(b in (9, 10, 13) or 32 <= b <= 126 for b in sample)
            if 100 * printable >= 95 * len(sample):
                return b"SF11" if option == b"BF11" else b"MF12"
        return select(source, b"MIX12")
    if option == b"EX12":
        if source.stat().st_size <= 8 << 20:
            with source.open("rb") as stream:
                header = stream.read(20)
            if x86_elf(header):
                return b"CT12"
        return select(source, b"MIX12")
    if option == b"MIX12":
        size = source.stat().st_size
        if size > 1 << 22:
            return select(source, b"FAST12")
        if size > 1 << 20:
            return b"MS12"
        lag = base.raster_stride(source)
        if lag:
            return b"MS12" if lag <= 56 else b"RBC1"
        return b"FW12" if regular_lines(source) else b"FC12"
    if option == b"FAST12":
        method = select(source, b"LEAN12")
        return {b"LA12": b"FC12", b"LW12": b"FW12"}.get(method, method)
    if option == b"LEAN12":
        method = select(source, b"AUTO9")
        return {b"PFX1": b"LA12", b"PWR1": b"LW12"}.get(method, method)
    if option == b"AUTO11":
        if source.stat().st_size > 1 << 20:
            return select(source, b"AUTO10")
        lag = base.raster_stride(source)
        if lag:
            return b"MS12" if lag <= 56 else b"RBC1"
        return b"FLW1" if regular_lines(source) else b"LG32"
    if option == b"LAG32":
        method = select(source, b"AUTO10")
        return b"LG32" if method == b"FLD1" else method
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


def process_pieces(runner, magic, src, dst, scratch, n, *, decode, workers):
    """RFC 0206. Bound live subprocesses and drain in stream order."""
    if workers not in (1, 2):
        raise ValueError("expected one or two workers")
    pending = deque()

    def finish():
        proc, piece, code, size = pending.popleft()
        with proc:
            if proc.wait():
                raise subprocess.CalledProcessError(proc.returncode, proc.args)
        if decode:
            with piece.open("rb") as tmp:
                transfer(tmp, dst, size)
                if tmp.read(1):
                    raise ValueError("excess output")
        else:
            length = code.stat().st_size
            if not 1 <= length <= 2 * size + 8:
                raise ValueError("invalid encoded extent")
            dst.write(SIZE.pack(length))
            with code.open("rb") as tmp:
                shutil.copyfileobj(tmp, dst)
        piece.unlink()
        code.unlink()

    try:
        for i, start in enumerate(range(0, n, PIECE)):
            if len(pending) == workers:
                finish()
            size = min(n - start, PIECE)
            suffix = str(i % workers) if workers > 1 else ""
            piece = scratch / ("piece" + suffix)
            code = scratch / ("code" + suffix)
            if decode:
                length, = SIZE.unpack(base.read_exact(src, SIZE.size))
                if not 1 <= length <= 2 * size + 8:
                    raise ValueError("invalid coded extent")
                with code.open("xb") as tmp:
                    transfer(src, tmp, length)
                args = [runner, "decode", code, piece, str(size), METHODS[magic]]
            else:
                with piece.open("xb") as tmp:
                    transfer(src, tmp, size)
                args = [runner, "encode", piece, code, METHODS[magic]]
            pending.append((subprocess.Popen(args), piece, code, size))
        while pending:
            finish()
    finally:
        for proc, *_ in pending:
            with proc:
                proc.kill()


def token_encode(runner, sorter, source, target, scratch, workers):
    """RFC 0287. The dictionary precedes one ordinary RMG1 block."""
    block, ordered, header = (scratch / name for name in ("block", "sorted", "header"))
    subprocess.run([runner, "token-encode", source, block, header], check=True)
    n = block.stat().st_size
    with block.open("rb") as src:
        crc = transfer(src, None, n)
    with target.open("xb") as dst:
        dst.write(header.read_bytes())
        header.unlink()
        dst.write(base.HEADER.pack(b"RMG1", n))
        if split_enabled(n):
            consume_tokens(runner, sorter, block, scratch, dst, n, crc, workers)
        else:
            encode_block(runner, sorter, block, ordered, scratch, dst, n, crc, b"RMG1", workers)


def consume_tokens(runner, sorter, block, scratch, dst, n, crc, workers):
    """RFC 0299. Release sorted suffixes before assembling the stream."""
    if workers not in (1, 2):
        raise ValueError("expected one or two workers")
    primary = int(subprocess.check_output([sorter, "sort-consume", block]))
    if not 1 <= primary <= n or block.stat().st_size != n:
        raise ValueError("invalid consumed sort")
    dst.write(INFO.pack(primary, crc))
    pending = deque()
    codes = []

    def finish():
        proc, start, code, size = pending.popleft()
        with proc:
            if proc.wait():
                raise subprocess.CalledProcessError(proc.returncode, proc.args)
        if not 1 <= code.stat().st_size <= 2 * size + 8:
            raise ValueError("invalid encoded extent")
        # No worker still needs bytes at or above start.
        os.truncate(block, start)
        codes.append(code)

    try:
        for start in reversed(range(0, n, PIECE)):
            if len(pending) == workers:
                finish()
            size = min(n - start, PIECE)
            code = scratch / f"code-{start}"
            args = [runner, "encode-rmg-slice", block, str(start), str(size)]
            with code.open("xb") as out:
                pending.append((subprocess.Popen(args, stdout=out), start, code, size))
        while pending:
            finish()
    finally:
        for proc, *_ in pending:
            with proc:
                proc.kill()
    block.unlink()
    for code in reversed(codes):
        dst.write(SIZE.pack(code.stat().st_size))
        with code.open("rb") as tmp:
            shutil.copyfileobj(tmp, dst)
        code.unlink()


def encode_block(runner, sorter, block, ordered, scratch, dst, n, crc, magic, workers):
    primary = int(subprocess.check_output([sorter, "sort", block, ordered]))
    block.unlink()
    if not 1 <= primary <= n:
        raise ValueError("invalid sort index")
    dst.write(INFO.pack(primary, crc))
    with ordered.open("rb") as data:
        process_pieces(runner, magic, data, dst, scratch, n,
                       decode=False, workers=workers)
        if data.read(1):
            raise ValueError("extra sorted bytes")
    ordered.unlink()


def wide_encode(runner, sorter, source, target, scratch, magic, workers=1):
    if magic == b"DH01":
        return token_encode(runner, sorter, source, target, scratch, workers)
    remain = source.stat().st_size
    if not 0 <= remain <= base.MAX_OUTPUT:
        raise ValueError("input too large")
    block, ordered = scratch / "block", scratch / "sorted"
    with source.open("rb") as src, target.open("xb") as dst:
        dst.write(base.HEADER.pack(magic, remain))
        while remain:
            n = min(remain, GLOBAL_BLOCK if magic in (b"RSJ4", b"RMA1", b"RMG1") else BLOCK)
            with block.open("xb") as tmp:
                crc = transfer(src, tmp, n)
            encode_block(runner, sorter, block, ordered, scratch, dst, n, crc, magic, workers)
            remain -= n
        if src.read(1):
            raise ValueError("input grew")


def wide_decode(runner, sorter, source, target, scratch, limit, workers=1):
    block, ordered = scratch / "block", scratch / "sorted"
    with source.open("rb") as src:
        magic, remain = base.HEADER.unpack(base.read_exact(src, base.HEADER.size))
        if magic == b"DH01":
            offset, size = map(int, subprocess.check_output(
                [runner, "token-header", source, str(limit)]).split())
            src.seek(offset)
            inner, count = base.HEADER.unpack(base.read_exact(src, base.HEADER.size))
            if inner != b"RMG1" or not 1 <= count <= size <= limit:
                raise ValueError("invalid token body")
            primary, crc = INFO.unpack(base.read_exact(src, INFO.size))
            if split_enabled(count):
                if not 1 <= primary <= count:
                    raise ValueError("invalid primary")
                # Publish only verified bytes, without replacing an existing path.
                with TemporaryDirectory(dir=target.parent) as work:
                    staged = Path(work) / "output"
                    direct_pieces(runner, src, staged, count, workers)
                    if src.read(1):
                        raise ValueError("trailing token data")
                    join_tokens(runner, sorter, source, staged, scratch,
                                primary, count, crc, size)
                    os.link(staged, target)
                return
            else:
                decode_column(runner, src, ordered, scratch, inner, count, primary, workers)
            if src.read(1):
                raise ValueError("trailing token data")
            restore_column(sorter, block, ordered, scratch, count, primary, crc)
            restored = scratch / "expanded"
            subprocess.run([runner, "token-expand", source, block, restored, str(size)], check=True)
            block.unlink()
            with restored.open("rb") as data, target.open("xb") as dst:
                shutil.copyfileobj(data, dst)
            restored.unlink()
            return
        with target.open("xb") as dst:
            decode_stream(runner, sorter, src, dst, scratch, limit, workers, magic, remain)


def decode_stream(runner, sorter, src, dst, scratch, limit, workers, magic, remain):
    block, ordered = scratch / "block", scratch / "sorted"
    if magic not in METHODS or not remain <= limit <= base.MAX_OUTPUT:
        raise ValueError("invalid method or limit")
    while remain:
        n = min(remain, GLOBAL_BLOCK if magic in (b"RSJ4", b"RMA1", b"RMG1") else BLOCK)
        primary, crc = INFO.unpack(base.read_exact(src, INFO.size))
        decode_column(runner, src, ordered, scratch, magic, n, primary, workers)
        restore_column(sorter, block, ordered, scratch, n, primary, crc)
        with block.open("rb") as tmp:
            shutil.copyfileobj(tmp, dst)
        block.unlink()
        remain -= n
    if src.read(1):
        raise ValueError("trailing data")


def split_enabled(n):
    return n > SPLIT_THRESHOLD and os.environ.get("TAK_WIDE_SPLIT") == "1"


def join_tokens(runner, sorter, source, staged, scratch, primary, n, crc, size):
    plan = scratch / "ranges"
    subprocess.run([sorter, "inverse-consume", staged, plan, str(primary)], check=True)
    subprocess.run([runner, "token-inplace", source, staged, plan,
                    str(size), str(n), str(crc)], check=True)
    plan.unlink()


def direct_pieces(runner, src, ordered, n, workers):
    """RFC 0295. Independent file positions, no overlapping output ranges."""
    if workers not in (1, 2):
        raise ValueError("expected one or two workers")
    extent = os.fstat(src.fileno()).st_size
    pending = deque()

    def finish():
        with pending.popleft() as proc:
            if proc.wait():
                raise subprocess.CalledProcessError(proc.returncode, proc.args)

    with ordered.open("xb"):
        pass
    try:
        for start in range(0, n, PIECE):
            if len(pending) == workers:
                finish()
            size = min(n - start, PIECE)
            length, = SIZE.unpack(base.read_exact(src, SIZE.size))
            offset = src.tell()
            if not 1 <= length <= 2 * size + 8 or offset + length > extent:
                raise ValueError("invalid coded extent")
            src.seek(length, os.SEEK_CUR)
            args = [runner, "decode-rmg-slice", src.name, str(offset),
                    str(length), str(size)]
            with ordered.open("r+b") as dst:
                dst.seek(start)
                pending.append(subprocess.Popen(args, stdout=dst))
        while pending:
            finish()
    finally:
        for proc in pending:
            with proc:
                proc.kill()
    if ordered.stat().st_size != n:
        raise ValueError("invalid sorted size")


def decode_column(runner, src, ordered, scratch, magic, n, primary, workers):
    if not 1 <= primary <= n:
        raise ValueError("invalid primary")
    with ordered.open("xb") as data:
        process_pieces(runner, magic, src, data, scratch, n,
                       decode=True, workers=workers)


def restore_column(sorter, block, ordered, scratch, n, primary, crc):
    if split_enabled(n):
        subprocess.run([sorter, "inverse-split", ordered, block, str(primary),
                        scratch / "fragments"], check=True)
    else:
        subprocess.run([sorter, "inverse", ordered, block, str(primary)], check=True)
    ordered.unlink()
    with block.open("rb") as tmp:
        if transfer(tmp, None, n) != crc or tmp.read(1):
            raise ValueError("invalid restored block")


def main():
    mode, shared, runner, sorter, src, dst, arg = sys.argv[1:]
    source, target = Path(src), Path(dst)
    workers = int(os.environ.get("TAK_WIDE_WORKERS", "1"))
    with TemporaryDirectory() as directory:
        scratch = Path(directory)
        if mode == "encode":
            magic = select(source, arg.encode("ascii"))
            if magic in METHODS or magic == b"DH01":
                wide_encode(runner, sorter, source, target, scratch, magic, workers)
            else:
                base.encode(base.load(shared), runner, source, target, scratch, magic)
        elif mode == "decode":
            with source.open("rb") as stream:
                magic = base.read_exact(stream, 4)
            if magic in METHODS or magic == b"DH01":
                wide_decode(runner, sorter, source, target, scratch, int(arg), workers)
            else:
                base.decode(base.load(shared), runner, source, target, scratch, int(arg))
        else:
            raise ValueError("invalid operation")


if __name__ == "__main__":
    main()
