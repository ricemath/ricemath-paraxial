"""Run each example of docs/c-api.md and compare its output with the page.

Usage: python3 -I capi/tests/check_page_examples.py <page> <static-library>
A block ```c followed by "Printed:" and a block ```text is one example. A block without
`int main` is put in a main function. The gate runs this check.
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
PAIR = re.compile(r"```c\n((?:(?!```).)*)```\n\nPrinted:\n\n```text\n((?:(?!```).)*)```", re.S)
WRAP = '#include "ricemath_paraxial.h"\n#include <inttypes.h>\n#include <stdio.h>\n\nint main(void)\n{\n%s    return 0;\n}\n'


def program(block: str) -> str:
    """Give a complete C program for one block."""
    if "int main" in block:
        return block
    return WRAP % "".join("    " + line + "\n" if line else "\n" for line in block.split("\n")).rstrip(" ")


def run_block(block: str, library: str) -> str:
    """Compile and run one block. Give its standard output."""
    with tempfile.TemporaryDirectory() as tmp:
        src, exe = Path(tmp) / "ex.c", Path(tmp) / "ex"
        src.write_text(program(block), encoding="utf-8")
        cmd = ["cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I",
               str(ROOT / "capi/include"), str(src), library, "-ldl", "-lpthread", "-lm", "-o", str(exe)]
        subprocess.run(cmd, check=True)
        return subprocess.run([str(exe)], check=True, capture_output=True, text=True).stdout


def main() -> int:
    """Check every example. Give 1 when one differs."""
    page = Path(sys.argv[1]).read_text(encoding="utf-8")
    pairs = PAIR.findall(page)
    faults = 0
    for block, shown in pairs:
        actual = run_block(block, sys.argv[2])
        if actual != shown:
            faults += 1
            print("page example differs:\n" + block + "page:\n" + shown + "actual:\n" + actual, file=sys.stderr)
    if len(pairs) < 50:
        print(f"only {len(pairs)} examples found", file=sys.stderr)
        faults += 1
    print(f"check_page_examples: {len(pairs)} examples, {faults} faults")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
