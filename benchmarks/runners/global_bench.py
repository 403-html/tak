"""RFC 0206. Linux full enwik9 replay. Run in an empty disk directory."""
import csv
import os
from pathlib import Path
import shlex
import subprocess
import sys
import time

from checkpoint_baselines import digest


def limited(tool, cap):
    wrapper = Path.cwd() / ("limit-" + tool.name)
    with wrapper.open("x") as f:
        f.write(f'#!/bin/sh\nexec prlimit --as={cap}:{cap} {shlex.quote(str(tool))} "$@"\n')
    wrapper.chmod(0o700)
    return wrapper


def sample(pid, scratch):
    # Some kernels omit /proc/PID/task/PID/children. The benchmark
    # runs in its own session. Include every member of its group.
    total = 0
    children = 0
    for entry in Path("/proc").iterdir():
        if not entry.name.isdecimal():
            continue
        process = int(entry.name)
        try:
            if os.getpgid(process) != pid:
                continue
            status = (entry / "status").read_text().splitlines()
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            continue
        children += int(process != pid)
        total += sum(int(s.split()[1]) for s in status if s.startswith("VmRSS:"))
    disk = 0
    for p in scratch.glob("*/*"):
        try:
            disk += p.stat().st_size
        except FileNotFoundError:
            pass
    return total, disk, children


def main():
    source, library, model, sorter = [Path(p).resolve() for p in sys.argv[1:]]
    if digest(source) != "159b85351e5f76e60cbe32e04c677847a9ecba3adc79addab6f4c6c7aa3744bc":
        raise ValueError("unexpected source")
    scratch = Path.cwd() / "scratch"
    scratch.mkdir()
    artifact = Path.cwd() / "encoded"
    restored = Path.cwd() / "restored"
    tools = [library, limited(model, 486000000), limited(sorter, 972000000)]
    runner = Path(__file__).resolve().with_name("wide_runs.py")
    env = dict(os.environ, TMPDIR=str(scratch), TAK_WIDE_WORKERS="2")
    out = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    out.writerow("mode bytes sha256 seconds user_s system_s maxrss_kib sampled_sum_kib scratch_bytes children samples exit".split())
    for mode, src, dst, arg in [("encode", source, artifact, "FAST12"),
                                ("decode", artifact, restored, "1000000000")]:
        args = ["prlimit", "--as=28000000:1000000000", "/usr/bin/python3",
                runner, mode, *tools, src, dst, arg]
        peak = disk = count = samples = 0
        start = time.monotonic()
        with subprocess.Popen(args, env=env, start_new_session=True) as proc:
            while True:
                pid, status, usage = os.wait4(proc.pid, os.WNOHANG)
                if pid:
                    proc.returncode = os.waitstatus_to_exitcode(status)
                    break
                rss, space, children = sample(proc.pid, scratch)
                samples += 1
                peak = max(peak, rss)
                disk = max(disk, space)
                count = max(count, children)
                time.sleep(0.1)
        elapsed = time.monotonic() - start
        sha = digest(dst) if dst.exists() else "-"
        out.writerow([mode, dst.stat().st_size if dst.exists() else 0, sha, elapsed,
                      usage.ru_utime, usage.ru_stime, usage.ru_maxrss,
                      peak, disk, count, samples, proc.returncode])
        sys.stdout.flush()
        if proc.returncode or count != 2 or max(peak, usage.ru_maxrss) * 1024 > 10**9:
            raise RuntimeError("failed operation or resource limit")
        if mode == "encode" and sha != "23f13fbb77a43b16c7c5d0111b28a55701c6546dfb3e9f486567260658d69902":
            raise ValueError("reference mismatch")
    subprocess.run(["cmp", source, restored], check=True)


if __name__ == "__main__":
    main()
