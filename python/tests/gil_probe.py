# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys

PACKAGE = "pyrmathparaxial"


def state() -> bool | None:
    """Return whether the GIL is on, or None when the Python has no such flag."""
    check = getattr(sys, "_is_gil_enabled", None)
    return check() if check else None


def agrees(before: object, after: object, free_threaded: bool) -> bool:
    """Return True when the import did not change the GIL, and a free-threaded Python has it off."""
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    """Import the package and print both states."""
    before = state()
    importlib.import_module(PACKAGE)
    print(json.dumps({"before": before, "after": state()}))


if __name__ == "__main__":
    main()
