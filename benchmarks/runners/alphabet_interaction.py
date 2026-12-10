"""Reproduce the RFC 0133 paired complete-artifact comparison."""
import csv
from pathlib import Path
import sys

RAW = Path(__file__).resolve().parents[1] / "reports" / "raw"
PROFILES = ("RLS1", "RLC1", "ALS1", "ALC1")


def main():
    pairs = {}
    for source_file, suffix in [
        ("2026-12-05-local-alphabet-screen.tsv", "screen"),
        ("2026-12-05-local-alphabet-structured.tsv", "structured"),
        ("2026-12-05-local-alphabet-enwik9.tsv", "enwik9"),
        ("2026-12-10-alphabet-interaction-transfer.tsv", "Prospective"),
    ]:
        with (RAW / source_file).open() as source:
            for row in csv.DictReader(source, delimiter="\t"):
                profile = row["profile"]
                if profile not in PROFILES:
                    continue
                key = row.get("panel", suffix), row["file"]
                by_profile = pairs.setdefault(key, {})
                if profile in by_profile or row["exact"] != "true":
                    raise ValueError(f"duplicate or unverified stream for {key}")
                by_profile[profile] = row

    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(("panel", "file", "input_sha256", "without_alphabet_saved",
                     "with_alphabet_saved", "change_in_saving", "selection_ceiling"))
    for (panel, name), profiles in sorted(pairs.items()):
        inputs = {(r["input_sha256"], r["input_bytes"]) for r in profiles.values()}
        if len(inputs) != 1 or profiles.keys() != set(PROFILES):
            raise ValueError(f"incomplete comparison for {name}")
        smooth, chain, local_smooth, local_chain = (
            int(profiles[p]["artifact_bytes"]) for p in PROFILES
        )
        before = smooth - chain
        after = local_smooth - local_chain
        writer.writerow((panel, name, profiles["ALC1"]["input_sha256"],
                         before, after, after - before, max(0, -after)))


if __name__ == "__main__":
    main()
