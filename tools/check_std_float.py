"""Find method-call syntax of an inexact float function in the crate sources.

`2.0_f64.hypot(x)` calls the inherent method of the Rust standard library (the C library of
the system), so its last bits can differ between platforms. The crate must call `libm::hypot(a, b)`
for a concrete float, or `Float::hypot(a, b)` for a generic one. Exact functions (sqrt, abs,
floor, copysign) are not listed. Standard library only.

Usage: check_std_float.py [--self-test] [DIR ...]   (default DIR: src)
Exit status 1 when a call is found.
"""

import pathlib
import re
import sys

INEXACT = (
    "sin", "cos", "tan", "sin_cos", "asin", "acos", "atan", "atan2",
    "sinh", "cosh", "tanh", "asinh", "acosh", "atanh",
    "exp", "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10",
    "powf", "powi", "hypot", "cbrt", "mul_add",
)

CALL = re.compile(r"\.\s*(" + "|".join(INEXACT) + r")\s*(::<[^>]*>)?\s*\(")


def strip_comment(line: str) -> str:
    """Drop a // comment (a string containing // is rare in this crate; a miss is not a pass)."""
    index = line.find("//")
    return line if index < 0 else line[:index]


def find_calls(text: str, name: str = "<text>") -> list[str]:
    """Return one report line for each inexact std float method call in the text."""
    hits: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        code = strip_comment(line)
        hits.extend(
            f"{name}:{number}: .{match.group(1)}( on a float value; "
            f"use libm::{match.group(1)}(a, b) or Float::{match.group(1)}(a, b)"
            for match in CALL.finditer(code)
        )
    return hits


def scan(directories: list[str]) -> list[str]:
    """Return the report lines for every .rs file under the given directories."""
    hits: list[str] = []
    for directory in directories:
        for path in sorted(pathlib.Path(directory).rglob("*.rs")):
            hits.extend(find_calls(path.read_text(encoding="utf-8"), str(path)))
    return hits


def self_test() -> None:
    """Check that planted calls are found and the libm, trait and exact forms pass."""
    planted = "fn f(x: f64) -> f64 {\n    let y = 2.0_f64.hypot(x);\n    y\n}\n"
    assert len(find_calls(planted)) == 1, "a planted hypot call must be found"
    assert find_calls("let y = libm::hypot(2.0, x);\n") == [], "the libm form must pass"
    assert find_calls("let y = Float::hypot(h, s);\n") == [], "the trait form must pass"
    assert find_calls("let y = x.sqrt().abs().floor();\n") == [], "exact functions must pass"
    assert find_calls("// a.hypot(b) in a comment\n") == [], "a comment must pass"
    assert len(find_calls("let d = self.v.atan2(x.v);\n")) == 1, "a field receiver must be found"
    print("check_std_float: self-test ok")


def main(argv: list[str]) -> int:
    """Scan the directories (default src) and return the exit status."""
    if "--self-test" in argv:
        self_test()
        argv = [a for a in argv if a != "--self-test"]
    directories = argv or ["src"]
    hits = scan(directories)
    for hit in hits:
        print(hit)
    if hits:
        count = len(hits)
        print(f"check_std_float: {count} call(s) of an inexact std float method", file=sys.stderr)
        return 1
    print("check_std_float: no call of an inexact std float method")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
