"""RFC 0207. Build deterministic mixed byte streams and measure complete files."""
import argparse
import csv
import os
from pathlib import Path
import resource
import struct
import subprocess
import sys
import tempfile

import checkpoint_baselines as cb
from lean_bench import case


def sequence(target, files):
    with target.open('xb') as out:
        for path in sorted(files):
            name = path.name.encode('utf-8')
            out.write(struct.pack('<BI', len(name), path.stat().st_size))
            out.write(name)
            out.write(path.read_bytes())
    # Fix input metadata for tools which retain timestamps.
    os.utime(target, (1000000000, 1000000000))
    return target


def xz_case(src, tmp, *, x86=False):
    artifact, restored = tmp / 'a.xz', tmp / 'out'
    env = {k: v for k, v in os.environ.items() if not k.startswith('XZ_')}
    filters = ['--x86', '--lzma2=preset=9'] if x86 else ['-9']
    enc = cb.measure(['xz', *filters, '-T1', '-c', src], tmp, artifact, env)
    dec = cb.measure(['xz', '-d', '-T1', '-c', artifact], tmp, restored, env)
    subprocess.run(['cmp', '-s', src, restored], check=True)
    return ['xz-x86' if x86 else 'xz', src.name, src.stat().st_size, cb.digest(src),
            artifact.stat().st_size, cb.digest(artifact), *enc, *dec, 'true']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('panel', choices=['mixed', 'members', 'transfer'])
    for name in ('calgary', 'canterbury', 'libsais', 'model', 'sorter', 'zpaq'):
        parser.add_argument(name, type=lambda s: Path(s).resolve())
    args = parser.parse_args()
    resource.setrlimit(resource.RLIMIT_AS, (10**9, 10**9))
    cal, can = sorted(args.calgary.iterdir()), sorted(args.canterbury.iterdir())
    if len(cal) != 18 or len(can) != 11:
        raise ValueError('expected 18 Calgary and 11 Canterbury files')
    writer = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
    writer.writerow(('run profile file input_bytes input_sha256 artifact_bytes '
                     'artifact_sha256 encode_s encode_rss_kib encode_user_s encode_system_s '
                     'decode_s decode_rss_kib decode_user_s decode_system_s exact').split())
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        methods = ['FAST12', 'MIX12', 'zpaq5', 'xz']
        rounds = range(6)
        if args.panel == 'mixed':
            files = [sequence(root / 'calgary', cal), sequence(root / 'canterbury', can)]
        elif args.panel == 'members':
            files = can
        else:
            rounds = [6]
            packages = Path('/usr/lib/python3.13')
            files = [sequence(root / 'calgary.no', [p for p in cal if p.name != 'pic']),
                     sequence(root / 'canterbury.no', [p for p in can if p.name != 'ptt5']),
                     Path('/usr/lib/x86_64-linux-gnu/libc.so.6'),
                     sequence(root / 'python', [p for module in ('email', 'zipfile')
                                                for p in (packages / module).glob('*.py')]),
                     *cal]
        for i in rounds:
            order = methods[i % len(methods):] + methods[:i % len(methods)]
            for method in order:
                for path in files:
                    if i == 6 and method in ('xz', 'zpaq5') and not path.name.endswith('.no'):
                        continue
                    with tempfile.TemporaryDirectory() as tmp:
                        if method == 'xz':
                            result = xz_case(path, Path(tmp))
                        else:
                            result = case(method, path, Path(tmp), args)
                        writer.writerow([i, *result])
                        sys.stdout.flush()


if __name__ == '__main__':
    main()
