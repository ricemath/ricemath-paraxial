# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys
from pathlib import Path

PACKAGE = "pyrmathparaxial"


def state() -> bool | None:
    """Return whether the GIL is on, or None when the Python has no such flag."""
    check = getattr(sys, "_is_gil_enabled", None)
    return check() if check else None


def agrees(pair: tuple[object, object], *, free_threaded: bool) -> bool:
    """Return True when the import did not change the GIL, and a free-threaded Python has it off."""
    if free_threaded:
        return pair == (False, False)
    return pair[0] == pair[1]


def main() -> None:
    """Import the package and print both states."""
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))  # -I drops PYTHONPATH
    before = state()
    importlib.import_module(PACKAGE)
    print(json.dumps({"before": before, "after": state()}))


if __name__ == "__main__":
    main()
