"""Score one BWT block under a 1 GiB per-process virtual-address limit."""
import argparse
import ctypes
import hashlib
from pathlib import Path
import resource
import subprocess
import tempfile
import time

from block_runs import load


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ('library', 'probe', 'input'):
        parser.add_argument(arg, type=Path)
    parser.add_argument('--offset', type=int, default=0)
    parser.add_argument('--bytes', type=int)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument('--calibration-history', choices=('recent','pooled','rotation','delayed','split'))
    modes.add_argument('--rank-probe', choices=('successor', 'lookup', 'lookup-streak', 'extend', 'calibrated', 'alphabet', 'timescales', 'trust', 'simplex', 'persistence', 'escape', 'short-escape', 'joint', 'sharing', 'recency', 'successor-distribution', 'successor-gate', 'horizon', 'per-front'))
    modes.add_argument('--magnitude-regime', action='store_true')
    modes.add_argument('--exact-length', action='store_true')
    modes.add_argument('--winner-window', type=int, choices=(1, 32), default=1)
    modes.add_argument('--weight-history', choices=('recent','pooled','rotation','delayed'))
    parser.add_argument('--smooth', action='store_true', help='use the smoothed mixture control')
    args = parser.parse_args()
    if args.smooth and not (args.weight_history or args.calibration_history):
        parser.error('--smooth requires a history selector')
    resource.setrlimit(resource.RLIMIT_AS, (1 << 30, 1 << 30))
    size = args.bytes if args.bytes is not None else args.input.stat().st_size - args.offset
    if not 0 < size <= 128 << 20 or args.offset < 0:
        parser.error('expected one nonempty block of at most 128 MiB')
    with args.input.open('rb') as src:
        src.seek(args.offset)
        data = bytearray(src.read(size))
    if len(data) != size:
        parser.error('short input')
    digest = hashlib.sha256(data).hexdigest()
    lib = load(args.library)
    buf = (ctypes.c_uint8 * size).from_buffer(data)
    work = (ctypes.c_int32 * (size + 1))()
    primary = lib.libsais_bwt(buf, buf, work, size, 0, None)
    if not 1 <= primary <= size:
        raise ValueError('BWT failed')
    with tempfile.TemporaryDirectory(dir='/dev/shm') as tmp:
        path = Path(tmp) / 'sorted'
        path.write_bytes(data)
        if lib.libsais_unbwt(buf, buf, work, size, None, primary) != 0 or hashlib.sha256(data).hexdigest() != digest:
            raise ValueError('BWT round trip failed')
        del work, buf, data
        start = time.monotonic()
        mode = 'score-disagreement-32' if args.winner_window == 32 else 'score-disagreement'
        if args.magnitude_regime:
            mode = 'score-rank-magnitude-regime'
        if args.exact_length:
            mode = 'score-rank-exact-length'
        if args.rank_probe:
            mode = 'score-rank-' + args.rank_probe
        if args.calibration_history:
            prefix = 'score-history-smooth-' if args.smooth else 'score-history-'
            mode = prefix + args.calibration_history
        if args.weight_history:
            update = 'smooth' if args.smooth else 'chain'
            mode = f'score-weight-{update}-{args.weight_history}'
        subprocess.run([args.probe.resolve(), mode, path], check=True)
        elapsed = time.monotonic() - start
        r = resource.getrusage(resource.RUSAGE_CHILDREN)
        print('input', args.input.name, args.offset, size, digest, elapsed,
              r.ru_utime, r.ru_stime, r.ru_maxrss, sep='\t')


if __name__ == '__main__':
    main()
