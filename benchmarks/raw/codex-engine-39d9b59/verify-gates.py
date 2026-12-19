"""Summarize gates; a missing test executable or status is not a pass."""
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parent
revision = '39d9b59e447488be8a33ae32f2c92f34afd14cbe'
result = re.compile(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored', re.M)
launch = re.compile(r'^\s+(?:Running|Doc-tests)\s', re.M)
success = True
for platform, location, kf1, min_passes in (
    ('windows', 'qualification', 'kf1-direct', 699),
    ('linux', 'linux/results', 'kf1-direct-feature', 696),
):
    folder = root / location
    status = (folder / 'status.txt').read_text(encoding='utf-8', errors='replace')
    assert revision in status, platform
    codes = dict(re.findall(r'^([a-z0-9-]+) rc=(\d+)$', status, re.M))
    print(platform)
    for name in ('fmt', 'clippy', 'default', kf1, 'kf2', 'all-features', 'doctests', 'recovery', 'snapshots'):
        path = folder / f'{name}.log'
        if not path.exists() or name not in codes:
            print(f'  {name}: INCOMPLETE')
            success = False
            continue
        log = path.read_text(encoding='utf-8', errors='replace')
        matched = result.findall(log)
        if name in ('fmt', 'clippy'):
            expected_launches, min_tests = 0, 0
        elif name in ('recovery', 'snapshots', 'doctests'):
            expected_launches, min_tests = {'recovery': (1, 22), 'snapshots': (1, 3), 'doctests': (3, 6)}[name]
        else:
            expected_launches, min_tests = 21, min_passes
        passed = sum(int(p) for _, p, _, _ in matched)
        failed = sum(int(f) for _, _, f, _ in matched)
        ignored = sum(int(i) for _, _, _, i in matched)
        launches = len(launch.findall(log))
        ok = (codes[name] == '0' and launches == expected_launches == len(matched)
              and passed >= min_tests and failed == 0 and all(m[0] == 'ok' for m in matched))
        success &= ok
        print(f'  {name}: {"PASS" if ok else "NOT PASS"} rc={codes[name]} '
              f'launches={launches} summaries={len(matched)} passed={passed} failed={failed} ignored={ignored}')
    if platform == 'windows':
        for shape in ('base', 'indexed'):
            for seed in range(1, 6):
                label = f'sqldiff-{shape}-{seed}'
                ok = codes.get(label) == codes.get(f'{label}-generate') == '0'
                success &= ok
                print(f'  {label}: {"PASS" if ok else "NOT PASS"}')
    completed = f'finished {platform} status=0' in status
    print(f'  complete successful script: {completed}')
    success &= completed
sys.exit(not success)
