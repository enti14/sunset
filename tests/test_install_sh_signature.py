"""Runs tests/install_sh_signature.sh: packaging/server/install.sh installs only a release sunset-verify checked.

PURPOSE: keep install.sh's signature check and its refusals from regressing (docs/release-flow.md, "Signed checksums").
REFS: tests/install_sh_signature.sh, tools/ci/sign_release.sh, tests/it/install.rs in sunset-release-sign (the daily
run builds sunset-verify with its test-key feature and sets SUNSET_VERIFY_TEST_BIN).
Skips quietly on Windows, without bash or OpenSSL 3, and without SUNSET_VERIFY_TEST_BIN: a by-hand run needs a built
verifier. Headless, no network.
"""

import os
import shutil
import subprocess
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("install_sh_signature.sh")


class InstallShSignature(unittest.TestCase):
    # install.sh installs the Linux and macOS server and refuses anything else, and a bare "bash" on Windows is
    # System32's WSL one (#5383), which can't see the host's paths.
    @unittest.skipIf(os.name == "nt", "install.sh is for Linux and macOS")
    @unittest.skipUnless(shutil.which("bash") and shutil.which("openssl"), "bash and openssl needed")
    @unittest.skipUnless(os.environ.get("SUNSET_VERIFY_TEST_BIN"), "SUNSET_VERIFY_TEST_BIN (the daily run sets it) needed")
    def test_signature_cases(self):
        run = subprocess.run(["bash", str(SCRIPT)], capture_output=True, text=True, timeout=300)
        if run.returncode == 77:
            self.skipTest(run.stdout.strip())
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)


if __name__ == "__main__":
    unittest.main()
