"""RFC 0201. Linux, one worker. Pass absolute or relative paths to built tools."""
import argparse
import csv
import os
from pathlib import Path
import resource
import subprocess
import sys
import tempfile

import checkpoint_baselines as cb


def case(method, path, tmp, args):
    if method == 'lrzip':
        return cb.run(method, 'lrzip', path, tmp)
    if method == 'ppm64':
        return cb.run(method, '7za', path, tmp)
    if method == 'bz16':
        return cb.run(method, 'bzip3', path, tmp)
    if method == 'zpaq5':
        return cb.run(method, args.zpaq, path, tmp)
    runner = [sys.executable, Path(__file__).resolve().with_name('wide_runs.py')]
    tools = [args.libsais, args.model, args.sorter]
    art, out = tmp / 'artifact', tmp / 'restored'

    def call(mode, *params):
        return cb.measure([*runner, mode, *tools, *params], tmp, os.devnull, os.environ)

    modes = {'NATIVE12': 'small-pack', 'NMIX12': 'small-mix', 'NSORT': 'small-sort',
             'NPAIRED': 'small-paired', 'NMEDIUM': 'small-medium',
             'NRETAIN': 'small-retain', 'NPROSE': 'small-prose',
             'NTINY': 'small-tiny', 'NASSOC': 'small-assoc',
             'NLIGHT': 'small-light', 'NCACHE': 'small-cache', 'NMASS': 'small-mass', 'NSLIM': 'small-slim', 'NCOL': 'small-columns'}
    if method in modes:
        mode = modes[method]
        enc = cb.measure([args.model, mode, path, art], tmp, os.devnull, os.environ)
        dec = cb.measure([args.model, 'small-unpack', art, out, str(path.stat().st_size)],
                         tmp, os.devnull, os.environ)
    else:
        enc = call('encode', path, art, method)
        dec = call('decode', art, out, str(path.stat().st_size))
    subprocess.run(['cmp', '-s', path, out], check=True)
    return [method, path.name, path.stat().st_size, cb.digest(path),
            art.stat().st_size, cb.digest(art), *enc, *dec, 'true']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('calgary', 'libsais', 'model', 'sorter', 'zpaq'):
        parser.add_argument(key, type=lambda s: Path(s).resolve())
    parser.add_argument('transfer', nargs='+', type=lambda s: Path(s).resolve())
    parser.add_argument('--candidate', choices=['LEAN12', 'FAST12'], default='LEAN12')
    args = parser.parse_args()
    resource.setrlimit(resource.RLIMIT_AS, (10**9, 10**9))
    files = sorted(args.calgary.iterdir())
    if len(files) != 18 or sum(p.stat().st_size for p in files) != 3251493:
        raise ValueError('expected the 18 Calgary members')
    writer = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
    writer.writerow(('run profile file input_bytes input_sha256 artifact_bytes '
                     'artifact_sha256 encode_s encode_rss_kib encode_user_s encode_system_s '
                     'decode_s decode_rss_kib decode_user_s decode_system_s exact').split())
    for i in range(7):
        methods = ['AUTO9', args.candidate, 'zpaq5']
        methods = methods[i % 3:] + methods[:i % 3]
        if i == 6:
            methods = ['AUTO9', args.candidate]
            files = args.transfer
        for method in methods:
            for path in files:
                with tempfile.TemporaryDirectory() as tmp:
                    writer.writerow([i, *case(method, path, Path(tmp), args)])
                    sys.stdout.flush()


if __name__ == '__main__':
    main()
