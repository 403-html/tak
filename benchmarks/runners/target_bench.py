"""RFC 0219. Measure complete executable streams on Linux."""
import argparse
import csv
from pathlib import Path
import resource
import sys
import tempfile

from lean_bench import case
from mixed_bench import xz_case


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('libsais', 'model', 'sorter', 'zpaq'):
        parser.add_argument(name, type=lambda s: Path(s).resolve())
    parser.add_argument('inputs', nargs='+', type=Path)
    parser.add_argument('--screen', action='store_true')
    parser.add_argument('--profiles', default='MIX12,EX12,zpaq5,xz')
    args = parser.parse_args()
    resource.setrlimit(resource.RLIMIT_AS, (10**9, 10**9))
    writer = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
    writer.writerow(('run profile file input_bytes input_sha256 artifact_bytes '
                     'artifact_sha256 encode_s encode_rss_kib encode_user_s encode_system_s '
                     'decode_s decode_rss_kib decode_user_s decode_system_s exact').split())
    methods = args.profiles.split(',')
    for i in range(1 if args.screen else 6):
        offset = i % len(methods)
        for method in methods[offset:] + methods[:offset]:
            for path in args.inputs:
                with tempfile.TemporaryDirectory() as directory:
                    tmp = Path(directory)
                    src = path.resolve()
                    if method in ('xz', 'xz-x86'):
                        result = xz_case(src, tmp, x86=method == 'xz-x86')
                    else:
                        result = case(method, src, tmp, args)
                    writer.writerow([i, *result])
                    sys.stdout.flush()


if __name__ == '__main__':
    main()
