"""Measure one external profile on one file with Linux wait4 accounting."""
import argparse
import csv
import hashlib
import os
from pathlib import Path
import resource
import subprocess
import sys
import tempfile
import time


def digest(path):
    with path.open('rb') as src:
        return hashlib.file_digest(src, 'sha256').hexdigest()


def measure(args, cwd, stdout, env):
    start = time.monotonic()
    with open(stdout, 'wb') as out:
        proc = subprocess.Popen(args, cwd=cwd, stdout=out, env=env)
        _, status, usage = os.wait4(proc.pid, 0)
        proc.returncode = os.waitstatus_to_exitcode(status)
    if proc.returncode:
        raise subprocess.CalledProcessError(proc.returncode, args)
    return [f'{time.monotonic()-start:.6f}', usage.ru_maxrss,
            f'{usage.ru_utime:.6f}', f'{usage.ru_stime:.6f}']


def run(profile, exe, src, tmp, config=None):
    out = tmp / 'restored'
    arc = tmp / {'ppm64': 'a.7z', 'ppmd': 'a.7z', 'zpaq5': 'a.zpaq', 'lrzip': 'a.lrz'}.get(profile, 'artifact')
    enc_stdout = dec_stdout = os.devnull
    if profile in ('ppmd', 'ppm64'):
        memory = 64 if profile == 'ppm64' else 1630
        enc = ['a', '-t7z', f'-m0=PPMd:mem={memory}m:o=10', '-mmt=1', '-mtm=off', arc, src.name]
        dec = ['x', '-so', arc]
        dec_stdout = out
    elif profile == 'max6':
        arc = tmp / 'a.zpaq'
        enc = ['a', arc, src.name, '-m', 's10.0.5f' + str(config), '-threads', '1']
        dec = ['x', arc, src.name, '-to', out, '-threads', '1']
    elif profile == 'paq8px':
        enc = ['-12L', src.name, arc]
        dec = ['-d', arc, out]
    elif profile == 'zpaq5':
        enc = ['a', arc, src.name, '-method', '5', '-threads', '1']
        dec = ['x', arc, src.name, '-to', out, '-threads', '1']
    elif profile in ('bzip3', 'bz16'):
        enc = ['-e', '-b', '16' if profile == 'bz16' else '511', '-j', '1', '-c', src.name]
        dec = ['-d', '-j', '1', '-c', arc]
        enc_stdout, dec_stdout = arc, out
    elif profile == 'lrzip':
        enc = ['-z', '-L', '9', '-p', '1', '-m', '40', '-Q', '-o', arc, src.name]
        dec = ['-d', '-p', '1', '-m', '40', '-Q', '-o', out, arc]
    elif profile == 'bsc':
        enc = ['e', src.name, arc, '-b1000', '-e2']
        dec = ['d', arc, out]
    elif profile == 'kanzi':
        enc = ['-c', '-b', '1024M', '-t', 'RLT+TEXT+UTF', '-e', 'TPAQX',
               '-j', '1', '-i', src.name, '-o', arc]
        dec = ['-d', '-j', '1', '-i', arc, '-o', out]
    else:
        raise ValueError(profile)
    env = dict(os.environ, TMP=str(tmp), TMPDIR=str(tmp), LRZIP='NOCONFIG', OMP_NUM_THREADS='1')
    enc_stats = measure([exe, *enc], src.parent, enc_stdout, env)
    dec_stats = measure([exe, *dec], tmp, dec_stdout, env)
    subprocess.run(['cmp', '-s', src, out], check=True)
    return [profile, src.name, src.stat().st_size, digest(src), arc.stat().st_size,
            digest(arc), *enc_stats, *dec_stats, 'true']


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('profile', choices=('ppmd','zpaq5','bzip3','lrzip','bsc','kanzi','max6','paq8px'))
    parser.add_argument('executable', type=Path)
    parser.add_argument('inputs', type=Path, nargs='+')
    parser.add_argument('--config', type=Path, help='max6.cfg for ZPAQ 6.42')
    parser.add_argument('--address-limit-gib', type=int, default=7)
    parser.add_argument('--scratch', type=Path, default=Path('/dev/shm'))
    opts = parser.parse_args()
    if opts.profile == 'max6' and (not opts.config or not opts.config.is_file()):
        parser.error('max6 needs --config pointing to max6.cfg')
    if opts.address_limit_gib < 1:
        parser.error('address limit must be positive')
    resource.setrlimit(resource.RLIMIT_AS, (opts.address_limit_gib << 30, opts.address_limit_gib << 30))
    writer = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
    writer.writerow(['profile', 'file', 'input_bytes', 'input_sha256', 'artifact_bytes',
                     'artifact_sha256', 'encode_s', 'encode_rss_kib', 'encode_user_s',
                     'encode_system_s', 'decode_s', 'decode_rss_kib', 'decode_user_s',
                     'decode_system_s', 'exact'])
    for item in opts.inputs:
        with tempfile.TemporaryDirectory(dir=opts.scratch.resolve()) as directory:
            writer.writerow(run(opts.profile, opts.executable.resolve(), item.resolve(), Path(directory),
                                opts.config.resolve() if opts.config else None))
            sys.stdout.flush()
