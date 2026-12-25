# Copyright (c) 2026 Kevin J. Rice
"""Check four threads against one thread, and that the import keeps the GIL off when it is off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import MISSING_C_EXPORTS, replay_rows, require
from test_threads import outcome

THREADS = 4
GIL_PROBE = (
    "import sys\n"
    "before = sys._is_gil_enabled()\n"
    "import pyrmathparaxial\n"
    "print(int(before), int(sys._is_gil_enabled()))\n"
)


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    rows, _ = replay_rows()
    available = [row for row in rows if row.name not in MISSING_C_EXPORTS]
    require(available, "no replay rows")
    serial = [outcome(row) for row in available]
    with ThreadPoolExecutor(max_workers=THREADS) as executor:
        parallel = list(executor.map(outcome, available))
    require(parallel == serial, "four-thread result bits differ from the one-thread run")


def test_import_keeps_gil_off() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    if not hasattr(sys, "_is_gil_enabled"):
        return
    probe = subprocess.run(  # Run only the fixed probe with this interpreter.
        [sys.executable, "-"],
        input=GIL_PROBE,
        capture_output=True,
        check=True,
        text=True,
        timeout=20,
    )
    before, after = (int(value) for value in probe.stdout.split())
    require(before == 1 or after == 0, "the import turned the GIL on")
