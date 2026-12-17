"""Experimental block sorting with the independent TAK run model."""

import ctypes as c
from pathlib import Path
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
import zlib

DIRECT_PROFILES = (b"LG32", b"RF18", b"SF11", b"QD12", b"MF12", b"CT12", b"MS12", b"FC12", b"FW12", b"LA12", b"LW12", b"RBC1", b"PFX1", b"PWR1", b"FLD1", b"FLW1")
REVERSED_PROFILES = (b"RRC1", b"RRS1")
BLOCK_SIZES = {
    b"LG32": 1 << 20,
    b"QD12": 1 << 23,
    b"RF18": 1 << 22,
    b"SF11": 1 << 22,
    b"MF12": 1 << 22,
    b"CT12": 1 << 22,
    b"MS12": 1 << 22,
    b"FC12": 1 << 20, b"FW12": 1 << 20,
    b"LA12": 1 << 20, b"LW12": 1 << 20,
    b"PFX1": 1 << 20,
    b"FLD1": 1 << 20,
    b"FLW1": 1 << 20,
    b"PWR1": 1 << 20,
    b"LMJ2": 200_000_000, b"LMP2": 200_000_000,
    b"RBC1": 128 << 20,
    b"LMJ1": 128 << 20, b"LMP1": 128 << 20,
    b"XGC1": 128 << 20, b"XGS1": 128 << 20,
    b"SGC1": 128 << 20, b"SGS1": 128 << 20, b"PJC1": 128 << 20, b"PJP1": 128 << 20, b"JAC1": 128 << 20, b"JAP1": 128 << 20, b"ELS1": 128 << 20, b"ATD1": 128 << 20, b"ATC1": 128 << 20, b"ATS1": 128 << 20,
    b"MSC1": 128 << 20, b"MSS1": 128 << 20,
    b"ALC1": 128 << 20, b"ALS1": 128 << 20,
    b"RRC1": 128 << 20, b"RRS1": 128 << 20,
    b"RLC1": 128 << 20, b"RLS1": 128 << 20,
    b"TCD9": 128 << 20, b"TCF9": 128 << 20, b"TCS9": 128 << 20, b"TCH9": 128 << 20,
    b"TGF8": 128 << 20, b"TGS8": 128 << 20, b"TGH8": 128 << 20,
    b"TRH7": 128 << 20, b"TRS7": 128 << 20,
    b"TTF6": 128 << 20, b"TTS6": 128 << 20, b"TTH6": 128 << 20,
    b"TBR1": 64 << 20, b"TBR3": 64 << 20, b"TBR4": 128 << 20,
    b"TKA5": 128 << 20, b"TKO5": 128 << 20, b"TKH5": 128 << 20,
    b"TCI4": 128 << 20, b"TCA4": 128 << 20, b"TCX4": 128 << 20,
    b"TCS3": 128 << 20, b"TCH3": 128 << 20,
    b"TLB0": 128 << 20,
    b"TLA2": 128 << 20, b"TLT2": 128 << 20,
    b"TCB2": 128 << 20, b"TCF2": 128 << 20,
    b"TCA1": 128 << 20, b"TCT1": 128 << 20,
    b"TBA8": 128 << 20, b"TBT8": 128 << 20, b"TBM9": 128 << 20,
}
HEADER = struct.Struct("<4sQ")
BLOCK = struct.Struct("<IIII")
MAX_OUTPUT = (1 << 32) - 1
BYTE_PTR = c.POINTER(c.c_uint8)
INDEX_PTR = c.POINTER(c.c_int32)


def load(path):
    library = c.CDLL(str(Path(path).resolve()))
    library.libsais_bwt.argtypes = [BYTE_PTR, BYTE_PTR, INDEX_PTR, c.c_int32, c.c_int32, INDEX_PTR]
    library.libsais_bwt.restype = c.c_int32
    library.libsais_unbwt.argtypes = [BYTE_PTR, BYTE_PTR, INDEX_PTR, c.c_int32, INDEX_PTR, c.c_int32]
    library.libsais_unbwt.restype = c.c_int32
    return library


def read_exact(source, length):
    data = source.read(length)
    if len(data) != length:
        raise ValueError("truncated TBR artifact")
    return data


def raster_stride(source):
    """RFC 0160. Spend at most one bounded prefix read before encoding."""
    with source.open("rb") as stream:
        data = stream.read(512 << 10)
    sample = data[512::61]
    if len(sample) < 256:
        return 0
    reference = int.from_bytes(sample, "little")

    def distance(lag):
        other = data[512 - lag:len(data) - lag:61]
        return (reference ^ int.from_bytes(other, "little")).bit_count()

    adjacent = distance(1)
    best, lag = min((distance(i), i) for i in range(8, 513))
    if best <= len(sample) and 4 * best < 3 * adjacent:
        return lag
    return 0


def select_profile(source):
    return b"RBC1" if raster_stride(source) else b"LMJ2"


def encode(library, runner, source, artifact, scratch, magic=b"TBR1"):
    if magic == b"AUTO":
        magic = select_profile(source)
    if magic not in BLOCK_SIZES:
        raise ValueError("unsupported TBR profile")
    block_size = BLOCK_SIZES[magic]
    size = source.stat().st_size
    if not 0 <= size <= MAX_OUTPUT:
        raise ValueError("TBR source too large")
    raw, coded = scratch / "sort", scratch / "code"
    with source.open("rb") as input_file, artifact.open("xb") as output:
        output.write(HEADER.pack(magic, size))
        remaining = size
        while remaining:
            length = min(block_size, remaining)
            data = bytearray(read_exact(input_file, length))
            crc = zlib.crc32(data)
            if magic in REVERSED_PROFILES:
                data.reverse()
            data_buf = (c.c_uint8 * length).from_buffer(data)
            workspace = (c.c_int32 * length)()
            primary = 1 if magic in DIRECT_PROFILES else library.libsais_bwt(data_buf, data_buf, workspace, length, 0, None)
            del workspace
            if not 1 <= primary <= length:
                raise ValueError("BWT failed")
            raw.write_bytes(data)
            subprocess.run([runner, "encode", raw, coded, magic.decode("ascii")], check=True)
            encoded = coded.read_bytes()
            if not 1 <= len(encoded) <= 2 * length + 8:
                raise ValueError("TBR compressed block too large")
            output.write(BLOCK.pack(length, primary, len(encoded), crc))
            output.write(encoded)
            del encoded, data_buf, data
            raw.unlink()
            coded.unlink()
            remaining -= length
        if input_file.read(1):
            raise ValueError("TBR input grew during encode")


def decode(library, runner, artifact, restored, scratch, limit):
    coded, raw = scratch / "code", scratch / "sort"
    with artifact.open("rb") as source, restored.open("xb") as output:
        magic, remaining = HEADER.unpack(read_exact(source, HEADER.size))
        if magic not in BLOCK_SIZES or not remaining <= limit <= MAX_OUTPUT:
            raise ValueError("invalid TBR header or output limit")
        block_size = BLOCK_SIZES[magic]
        while remaining:
            length, primary, code_len, crc = BLOCK.unpack(read_exact(source, BLOCK.size))
            if magic in DIRECT_PROFILES and primary != 1:
                raise ValueError("invalid direct marker")
            if (length != min(remaining, block_size) or not 1 <= primary <= length
                    or not 1 <= code_len <= 2 * length + 8):
                raise ValueError("invalid TBR block")
            coded.write_bytes(read_exact(source, code_len))
            subprocess.run([runner, "decode", coded, raw, str(length), magic.decode("ascii")], check=True)
            with raw.open("rb") as block:
                data = bytearray(read_exact(block, length))
                if block.read(1):
                    raise ValueError("oversized decoded block")
            data_buf = (c.c_uint8 * length).from_buffer(data)
            workspace = (c.c_int32 * (length + 1))()
            if magic not in DIRECT_PROFILES and library.libsais_unbwt(data_buf, data_buf, workspace, length, None, primary) != 0:
                raise ValueError("inverse BWT failed")
            del workspace
            if magic in REVERSED_PROFILES:
                data.reverse()
            if zlib.crc32(data) != crc:
                raise ValueError("TBR checksum mismatch")
            output.write(data)
            del data_buf, data
            coded.unlink()
            raw.unlink()
            remaining -= length
        if source.read(1):
            raise ValueError("extra data after TBR stream")


if __name__ == "__main__":
    mode, shared, runner, source, target, *extent = sys.argv[1:]
    with TemporaryDirectory(dir="/dev/shm") as directory:
        args = load(shared), runner, Path(source), Path(target), Path(directory)
        if mode == "encode" and len(extent) <= 1:
            encode(*args, *(value.encode("ascii") for value in extent))
        elif mode == "decode" and len(extent) == 1:
            decode(*args, int(extent[0]))
        else:
            raise ValueError("invalid TBR command")
