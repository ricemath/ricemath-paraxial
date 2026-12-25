"""List C uncertainty forms (_u, _propagate) and report those that cobol/ lacks.

The list is computed at run time from capi/include/*.h and cobol/copybooks/RMPU*.cpy;
it is never stored. A function counts once; its _f32 form counts with its f64 form.
A COBOL -U entry for name `a_b` is the copybook `RMPUAB.cpy`.
Exit code 0: nothing missing. Exit code 1: a function is missing.
"""

import argparse
import importlib.util
import sys
from pathlib import Path
from types import ModuleType

# Functions that cannot have a COBOL -U form: name -> reason (see docs/uncertainty-scope.md).
# "Not written yet" is not a reason. Empty: every C form has a COBOL -U form, and the
# section "COBOL -U forms" of docs/uncertainty-scope.md says "Still missing: none".
NO_COBOL_FORM: dict[str, str] = {}


def _ada_tool() -> ModuleType:
    """Load tools/ada_uncertain_coverage.py (the shared C header reader)."""
    path = Path(__file__).resolve().parent / "ada_uncertain_coverage.py"
    spec = importlib.util.spec_from_file_location("ada_uncertain_coverage", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


c_functions = _ada_tool().c_functions


def cobol_books(cobol_dir: Path) -> set[str]:
    """Return the upper-case names of the RMPU copybooks (without RMPU and .cpy)."""
    books = (cobol_dir / "copybooks").glob("RMPU*.cpy")
    return {p.stem[len("RMPU") :].upper() for p in books}


def missing(include_dir: Path, cobol_dir: Path) -> tuple[int, list[str]]:
    """Return the count of C functions and the names that cobol/ lacks."""
    full = c_functions(include_dir)
    have = cobol_books(cobol_dir)
    lacking = [
        n
        for n in full
        if n.replace("_", "").upper() not in have and n not in NO_COBOL_FORM
    ]
    return len(full), lacking


def main(argv: list[str]) -> int:
    """Run the tool; return the exit code."""
    root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--include", type=Path, default=root / "capi" / "include")
    parser.add_argument("--cobol", type=Path, default=root / "cobol")
    args = parser.parse_args(argv)
    total, lacking = missing(args.include, args.cobol)
    if not total:
        print("no uncertainty forms found in", args.include, file=sys.stderr)
        return 2
    print(f"C functions: {total}; missing in COBOL: {len(lacking)}")
    for name in lacking:
        print("missing:", name)
    return 1 if lacking else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
