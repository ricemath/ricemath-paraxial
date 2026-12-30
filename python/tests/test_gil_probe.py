# Copyright (c) 2026 Kevin J. Rice
"""Check that the import of the package does not switch the GIL on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import agrees

PROBE = Path(__file__).with_name("gil_probe.py")


def test_import_keeps_the_gil_state() -> None:
    """A fresh process shows the same state before and after the import."""
    done = subprocess.run(
        [sys.executable, "-I", str(PROBE)], capture_output=True, text=True, check=True
    )
    seen = json.loads(done.stdout)
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert agrees(seen["before"], seen["after"], free), seen


def test_compare_rejects_a_wrong_pair() -> None:
    """The compare function says no to a pair that changed, or to a lock in a free-threaded run."""
    assert not agrees(False, True, False)
    assert not agrees(True, True, True)
    assert not agrees(False, True, True)
    assert agrees(True, True, False)
    assert agrees(False, False, True)
