"""The types are part of the interface: mypy --strict must accept the package and the typing
examples (and reject the mistakes in them), and the stubs must match the native module."""

import subprocess
import sys
from pathlib import Path

from mypy import api

ROOT = Path(__file__).resolve().parent.parent


def test_mypy_accepts_the_package_and_rejects_the_mistakes() -> None:
    out, err, status = api.run(
        [
            "--strict",
            "--warn-unused-ignores",
            "--no-incremental",
            str(ROOT / "theory"),
            str(ROOT / "tests"),
        ]
    )
    assert status == 0, out + err


def test_stubs_match_the_native_module() -> None:
    result = subprocess.run(
        [
            sys.executable,
            "-m",
            "mypy.stubtest",
            "theory._native",
            "--allowlist",
            str(ROOT / "stubtest-allowlist.txt"),
        ],
        capture_output=True,
        text=True,
        cwd=ROOT,
    )
    assert result.returncode == 0, result.stdout + result.stderr
