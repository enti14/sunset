#!/usr/bin/env python3
"""Real clients over LAN, direct invitations and a local relay, with a server-thread host.

A Sunset Extra with no vanilla oracle: named_only in parity_hosts.json, so it runs only when named.
"""
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from tools import lab, test_friends
from tools.integration_env import suite_lock


if __name__ == '__main__':
    # The official executable: joining a friend is Play with Friends' hook, which sunset-client's
    # own executable doesn't register (docs/layers.md, "How a Sunset crate plugs in").
    subprocess.run(['cargo', 'build', '--locked', '--profile', 'fast', '-p', 'sunset-official', '-p', 'sunset-client-lib',
                    '-p', 'sunset-relay', '--bin', 'sunset-official', '--bin', 'sunset-ctl',
                    '--bin', 'sunset-relay', *lab.extras_game()], cwd=lab.ROOT, check=True)
    bins = lab.extras_target() / 'fast'
    sys.argv = [sys.argv[0], '--client', str(bins / 'sunset-official'),
                '--relay', str(bins / 'sunset-relay'), '--baseline',
                *(['--offscreen'] if sys.platform == 'darwin' else [])]
    with suite_lock():
        # The wrapper only selects binaries; test_friends isolates each game
        # through integration_env and lab.game_env.
        test_friends.main()
