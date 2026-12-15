"""Audit RFC 0205 complete artifact comparisons by input digest."""
import csv
from pathlib import Path
from statistics import median
import sys


def read(path):
    with path.open(newline="") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def audit(raw, trial, candidate):
    rows = read(trial)
    controls = [
        r for file in ("2026-12-03-general-purpose-checkpoints.tsv", "2026-12-14-max6.tsv")
        for r in read(raw / file) if r["corpus"] == "calgary"
    ]
    if any(r["exact"].lower() != "true" for r in rows + controls):
        raise ValueError("unverified restoration")
    profiles = ("AUTO9", candidate, "zpaq5")
    expected = {"ppmd", "bsc", "kanzi", "lrzip", "zpaq5", "bzip3", "max6"}
    rivals = {}
    for row in controls:
        key = row["input_sha256"], row["profile"]
        if key in rivals:
            raise ValueError("duplicate control")
        rivals[key] = int(row["artifact_bytes"])
    corpus = {digest for digest, _ in rivals}
    if len(corpus) != 18 or set(rivals) != {(h, m) for h in corpus for m in expected}:
        raise ValueError("incomplete controls")
    sizes = {}
    for profile in profiles:
        subset = [r for r in rows if r["profile"] == profile]
        for i in range(6):
            members = [r for r in subset if r["run"] == str(i)]
            if len(members) != 18 or {r["input_sha256"] for r in members} != corpus:
                raise ValueError("missing or duplicate member")
            for r in members:
                key = profile, r["input_sha256"]
                size = int(r["artifact_bytes"])
                if sizes.setdefault(key, size) != size:
                    raise ValueError("unstable size")
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(["member", "input_sha256", "bytes", "closest", "margin", "wins",
                     "encode_s", "decode_s", "encode_rss_kib", "decode_rss_kib"])
    for row in rows:
        if row["run"] != "1" or row["profile"] != candidate:
            continue
        digest = row["input_sha256"]
        size = sizes[candidate, digest]
        margins = [(rivals[digest, m] - size, m) for m in expected]
        margin, closest = min(margins)
        measured = [r for r in rows if r["profile"] == candidate
                    and r["input_sha256"] == digest and 1 <= int(r["run"]) <= 5]
        if len({r["artifact_sha256"] for r in measured}) != 1:
            raise ValueError("unstable candidate")
        times = [f'{median(float(r[k + "_s"]) for r in measured):.6f}'
                 for k in ("encode", "decode")]
        peaks = [max(int(r[k + "_rss_kib"]) for r in measured)
                 for k in ("encode", "decode")]
        writer.writerow([row["file"], digest, size, closest, margin,
                         sum(delta > 0 for delta, _ in margins), *times, *peaks])


if __name__ == "__main__":
    audit(Path(__file__).resolve().parents[1] / "reports" / "raw", Path(sys.argv[1]), sys.argv[2])
