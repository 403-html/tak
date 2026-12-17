"""Audit the measured Calgary results by input digest across M2a through M2g."""

import csv
from pathlib import Path
from statistics import median

RAW = Path(__file__).resolve().parents[1] / "reports" / "raw"
PROFILES = ("ppmd", "bzip3", "lrzip", "zpaq5", "bsc", "kanzi", "max6")


def rows(stem):
    with (RAW / f"{stem}.tsv").open(encoding="utf-8") as src:
        yield from csv.DictReader(src, delimiter="\t")


def panel(records):
    result = {}
    for row in records:
        name = row["file"]
        if row["exact"].lower() != "true" or name in result:
            raise ValueError(f"unverified or duplicate entry for {name}")
        result[name] = row
    if len(result) != 18:
        raise ValueError("expected 18 independent members")
    return result


def compare(reference, candidate):
    if reference.keys() != candidate.keys():
        raise ValueError("different member sets")
    for name in reference:
        for key in ("input_bytes", "input_sha256"):
            if reference[name][key] != candidate[name][key]:
                raise ValueError(f"{name} has a different {key}")


def main():
    measured = list(rows("2026-12-03-general-purpose-checkpoints"))
    measured.extend(rows("2026-12-14-max6"))
    rivals = {
        p: panel(r for r in measured if r["corpus"] == "calgary" and r["profile"] == p)
        for p in PROFILES
    }
    source = list(rows("2026-12-14-wrap-panel"))
    source.extend(r for r in rows("2026-12-14-nested-calgary") if r["policy"] == "AUTO10")
    # The current runner measures cmp separately. Keep the timing scope explicit.
    for r in rows("2026-12-17-lags-measured"):
        if r["panel"] == "cal" and r["profile"] == "AUTO11":
            source.append(dict(r, panel="Calgary", policy=r["profile"], round=r["run"],
                               encode_seconds=r["encode_s"], decode_seconds=r["decode_s"]))
    print("policy", "file", "artifact_bytes", "best_rival", "rival_bytes",
          "margin", "wins", "encode_s", "decode_s", "cmp_timed", "encode_peak_kib",
          "decode_peak_kib", sep="\t")
    for policy in ("AUTO8", "AUTO9", "AUTO10", "AUTO11"):
        decode = "decode_seconds" if policy == "AUTO11" else "decode_compare_seconds"
        runs = [
            panel(
                r for r in source
                if r["panel"] == "Calgary" and r["policy"] == policy
                and r["round"] == str(i)
            )
            for i in range(1, 6)
        ]
        first = runs[0]
        for other in [*runs[1:], *rivals.values()]:
            compare(first, other)
        for name in sorted(first):
            if len({(run[name]["artifact_bytes"], run[name]["artifact_sha256"])
                    for run in runs}) != 1:
                raise ValueError(f"unstable artifact for {name}")
            size = int(first[name]["artifact_bytes"])
            sizes = {p: int(t[name]["artifact_bytes"]) for p, t in rivals.items()}
            best = min(sizes, key=sizes.get)
            print(
                policy, name, size, best, sizes[best], sizes[best] - size,
                sum(size < n for n in sizes.values()),
                *(median(float(run[name][key]) for run in runs)
                  for key in ("encode_seconds", decode)),
                policy != "AUTO11",
                *(max(int(run[name][key]) for run in runs)
                  for key in ("encode_rss_kib", "decode_rss_kib")),
                sep="\t",
            )


if __name__ == "__main__":
    main()
