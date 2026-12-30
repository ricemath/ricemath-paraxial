# Copyright (c) 2026 Kevin J. Rice
"""Check that the import of the package does not switch the GIL on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import agrees

ROOT = Path(__file__).resolve().parents[2]


def test_import_keeps_the_gil_state() -> None:
    """A fresh process shows the same state before and after the import."""
    done = subprocess.run(  # Run only the probe file of this repository with this interpreter.
        [sys.executable, "-I", "python/tests/gil_probe.py"],
        cwd=ROOT,
        capture_output=True,
        check=True,
        text=True,
        timeout=20,
    )
    seen = json.loads(done.stdout)
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert agrees((seen["before"], seen["after"]), free_threaded=free), seen


def test_compare_rejects_a_wrong_pair() -> None:
    """The compare function says no to a pair that changed, or to a lock in a free-threaded run."""
    assert not agrees((False, True), free_threaded=False)
    assert not agrees((True, True), free_threaded=True)
    assert not agrees((False, True), free_threaded=True)
    assert agrees((True, True), free_threaded=False)
    assert agrees((False, False), free_threaded=True)
