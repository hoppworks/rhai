import errno
import os
import re
import sys
from pathlib import Path

e = Path(sys.argv[1])
pattern = re.compile(
    r'darwin_managed_cancel_boundary mode=(output|deadline) '
    r'leader=(\d+) worker=(\d+) leaf=(\d+) group=(\d+) '
    r'members_absent=true group_absent=true sentinel_live=true host_unchanged=true'
)
logs = [e / f'{mode}-red.log' for mode in ('output', 'deadline')]
logs += [e / f'{profile}-{mode}-green.log'
         for profile in ('base', 'sync', 'unchecked', 'sync-unchecked')
         for mode in ('output', 'deadline')]
for path in logs:
    matches = pattern.findall(path.read_text(errors='replace'))
    assert len(matches) == 1, (path, matches)
    mode, leader, worker, leaf, group = matches[0]
    assert int(leader) == int(group)
    for pid in (int(leader), int(worker), int(leaf)):
        try:
            os.kill(pid, 0)
        except ProcessLookupError as exc:
            assert exc.errno == errno.ESRCH
        else:
            raise AssertionError(f'owned {path.name} PID {pid} still exists')
    try:
        os.kill(-int(group), 0)
    except ProcessLookupError as exc:
        assert exc.errno == errno.ESRCH
    else:
        raise AssertionError(f'owned {path.name} group {group} still exists')
    print(f'{path.name}: mode={mode} leader={leader} worker={worker} leaf={leaf} group={group} all=ESRCH')
