"""List C uncertainty forms (_u, _propagate) and report those that ada/ lacks.

The list is computed at run time from capi/include/*.h and ada/src/*.ads; it is
never stored. A function counts once; its _f32 form counts with its f64 form.
--half first|second takes the first ceil(N/2) names of the sorted full C list
(or the rest). The split uses the full list, so adding Ada code does not move it.
Exit code 0: nothing missing. Exit code 1: a function is missing.
"""

import argparse
import re
import sys
from pathlib import Path

# Functions that cannot have an Ada uncertain form: name -> reason.
# "Not written yet" is not a reason. Empty: every C form has an Ada form.
NO_ADA_FORM: dict[str, str] = {}

C_FORM = re.compile(r"\brm_paraxial_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\s*\(")
ADA_DECL = re.compile(
    r"\b(?:function|procedure)\s+([A-Za-z0-9_]+)([^;]*?)(?:;|\bis\b)", re.DOTALL
)


def c_functions(include_dir: Path) -> list[str]:
    """Return the sorted names of the C functions with a _u or _propagate form."""
    names: set[str] = set()
    for header in sorted(include_dir.glob("*.h")):
        text = header.read_text(encoding="utf-8")
        names.update(match.group(1) for match in C_FORM.finditer(text))
    return sorted(names)


def ada_functions(ada_dir: Path) -> set[str]:
    """Names with a declaration that takes a Measured or Measured_Matrix."""
    found = set()
    for spec in sorted(ada_dir.rglob("*.ads")):
        text = re.sub(r"--[^\n]*", "", spec.read_text(encoding="utf-8"))
        for match in ADA_DECL.finditer(text):
            if re.search(r"\b(?:U\.)?Measured(?:_Matrix|_Array)?\b", match.group(2)):
                found.add(match.group(1).lower())
    return found


def split_half(names: list[str], half: str | None) -> list[str]:
    """Return the first half, the second half or all of the sorted names."""
    cut = (len(names) + 1) // 2
    if half == "first":
        return names[:cut]
    if half == "second":
        return names[cut:]
    return names


def main(argv: list[str]) -> int:
    """Run the tool; return the exit code."""
    root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--half", choices=["first", "second"])
    parser.add_argument("--include", type=Path, default=root / "capi" / "include")
    parser.add_argument("--ada", type=Path, default=root / "ada" / "src")
    args = parser.parse_args(argv)
    full = c_functions(args.include)
    if not full:
        print("no uncertainty forms found in", args.include, file=sys.stderr)
        return 2
    have = ada_functions(args.ada)
    chosen = split_half(full, args.half)
    missing = [n for n in chosen if n not in have and n not in NO_ADA_FORM]
    print(
        f"C functions: {len(full)}; checked: {len(chosen)}; missing in Ada: {len(missing)}"
    )
    for name in missing:
        print("missing:", name)
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
