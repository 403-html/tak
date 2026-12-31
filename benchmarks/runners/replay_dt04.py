"""RFC 0409. Replay one verified DT04 artifact with the private diagnostic build."""

import argparse
import hashlib
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import time

ARTIFACT = "eaa495e9133d0ece77256a32e7be6772df8ee72475f80b553e93416cd5a18f24"
COLUMN = "063269ac1b945b3163f6e7a9fb4a9365050458f2f178b1add39082c7c4d506f6"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def parse_costs(lines, payload):
    rows = [line.split() for line in lines]
    require(len(rows) == 160, "expected five stages of 32 groups")
    for index, row in enumerate(rows):
        require(len(row) == 3 and int(row[0]) == index, "invalid group")
        require(int(row[1]) >= 0 and row[1] == rows[index % 32][1], "count mismatch")
        require(0 <= float(row[2]) <= 12 * int(row[1]), "invalid ideal cost")
    final = sum(float(row[2]) for row in rows[128:]) / 8
    require(abs(final - payload) < 8, "payload cost mismatch")
    for group in range(32):
        yield [group, rows[group][1], *(row[2] for row in rows[group::32])]


def replay(model, source, directory):
    import resource

    resource.setrlimit(resource.RLIMIT_AS, (10**9, 10**9))
    column = hashlib.sha256()
    timings = ["piece payload_bytes sorted_bytes seconds user system rss_kib digest"]
    layers = ["piece group decisions before_copy_bits mixed_bits copy_corrected_bits binned_bits final_bits"]
    with source.open("rb") as stream, tempfile.TemporaryDirectory(dir=directory) as tmp:
        require(hashlib.file_digest(stream, "sha256").hexdigest() == ARTIFACT, "wrong DT04 stream")
        stream.seek(0)
        head = stream.read(376)
        remaining, = struct.unpack_from("<Q", head, 360)
        for piece in range(1, 9):
            size = min(remaining, 125_000_000)
            length, = struct.unpack("<I", stream.read(4))
            command = ["prlimit", "--as=480000000:480000000", model, "decode-rmg-slice",
                       source, str(stream.tell()), str(length), str(size)]
            with tempfile.TemporaryFile(dir=tmp) as output, tempfile.TemporaryFile(dir=tmp) as log:
                start = time.monotonic()
                child = subprocess.Popen(command, stdout=output, stderr=log)
                _, status, usage = os.wait4(child.pid, 0)
                elapsed = time.monotonic() - start
                child.returncode = os.waitstatus_to_exitcode(status)
                require(child.returncode == 0, "piece decode failed")
                output.seek(0)
                data = output.read(size + 1)
                require(len(data) == size, "wrong piece length")
                column.update(data)
                digest = hashlib.sha256(data).hexdigest()
                del data
                log.seek(0)
                for row in parse_costs(log.read().decode("ascii").splitlines(), length):
                    layers.append(" ".join(map(str, [piece, *row])))
                timings.append(" ".join(map(str, [piece, length, size, elapsed, usage.ru_utime,
                                                   usage.ru_stime, usage.ru_maxrss, digest])))
            stream.seek(length, 1)
            remaining -= size
        require(remaining == 0 and not stream.read(1), "unconsumed bytes")
    require(column.hexdigest() == COLUMN, "sorted digest mismatch")
    for name, rows in [("layers", layers), ("replay", timings)]:
        with (directory / (name + ".tsv")).open("x", encoding="ascii") as out:
            for row in rows:
                print(row.replace(" ", "\t"), file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("model", type=Path)
    parser.add_argument("stream", type=Path)
    parser.add_argument("output_directory", type=Path)
    args = parser.parse_args()
    replay(args.model.resolve(), args.stream, args.output_directory)
