"""Report C functions with a _u or _propagate form that go/ lacks a U or Propagate form for.

The list is computed at run time from capi/include/*.h and go/*.go (not the tests); it is
never stored. A function counts once; its _f32 form counts with its f64 form.
Exit code 0: nothing missing and every reason valid. Exit code 1: a form is missing or a
reason is empty or "not written yet". It reads no log file and writes no file.
"""

import argparse
import re
import sys
from pathlib import Path

# Functions that cannot have a Go uncertain form: name -> reason.
# "Not written yet" is not a reason. Empty: every C form has a Go form.
NO_GO_FORM: dict[str, str] = {}

C_FORM = re.compile(r"\brm_paraxial_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\s*\(")
BAD_REASONS = {"", "not written yet"}


def c_functions(include_dir: Path) -> list[str]:
    """Return the sorted names of the C functions with a _u or _propagate form."""
    names: set[str] = set()
    for header in sorted(include_dir.glob("*.h")):
        text = header.read_text(encoding="utf-8")
        names.update(match.group(1) for match in C_FORM.finditer(text))
    return sorted(names)


def camel(name: str) -> str:
    """Return the exported Go name of a snake_case C name."""
    return "".join(part.capitalize() for part in name.split("_"))


def go_exports(go_dir: Path) -> set[str]:
    """Return the exported top-level function names of the non-test files of go/."""
    found: set[str] = set()
    for source in sorted(go_dir.glob("*.go")):
        if source.name.endswith("_test.go"):
            continue
        text = source.read_text(encoding="utf-8")
        found.update(re.findall(r"^func ([A-Z][A-Za-z0-9]*)\b", text, re.MULTILINE))
    return found


def bad_reasons(reasons: dict[str, str]) -> list[str]:
    """Return the names whose reason is empty or 'not written yet'."""
    return [n for n, r in reasons.items() if r.strip().lower().rstrip(".") in BAD_REASONS]


def missing_forms(names: list[str], have: set[str], reasons: dict[str, str]) -> list[str]:
    """Return the missing Go names (U and Propagate forms) of the C functions."""
    out = []
    for name in names:
        if name in reasons:
            continue
        for suffix in ("U", "Propagate"):
            if camel(name) + suffix not in have:
                out.append(camel(name) + suffix)
    return out


def main(argv: list[str]) -> int:
    """Run the tool; return the exit code."""
    root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--include", type=Path, default=root / "capi" / "include")
    parser.add_argument("--go", type=Path, default=root / "go")
    args = parser.parse_args(argv)
    names = c_functions(args.include)
    if not names:
        print("no uncertainty forms found in", args.include, file=sys.stderr)
        return 2
    bad = bad_reasons(NO_GO_FORM)
    missing = missing_forms(names, go_exports(args.go), NO_GO_FORM)
    print(f"C functions: {len(names)}; reasoned: {len(NO_GO_FORM)}; missing in Go: {len(missing)}")
    for name in bad:
        print("bad reason:", name)
    for name in missing:
        print("missing:", name)
    return 1 if missing or bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
