# SPDX-FileCopyrightText: 2026 Revival Labs
# SPDX-License-Identifier: GPL-3.0-or-later

"""Verify that Qt diagnostics never expose synthetic private values."""

from __future__ import annotations

import subprocess
import sys


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: test_privacy_log.py <privacy-log-test-executable>", file=sys.stderr)
        return 2

    try:
        result = subprocess.run(
            [sys.argv[1]],
            check=False,
            capture_output=True,
            text=True,
            timeout=10,
        )
    except (OSError, subprocess.TimeoutExpired):
        print("privacy log test could not execute", file=sys.stderr)
        return 1

    expected = (
        "KRecipes: warning diagnostic suppressed\n"
        "KRecipes: critical diagnostic suppressed\n"
    )
    if result.returncode != 0 or result.stdout or result.stderr != expected:
        print("privacy log redaction test failed; diagnostic content suppressed", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
