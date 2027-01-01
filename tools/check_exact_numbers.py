# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits/tables.
"""Check Rust decimals using exact rational values and explicit documentation marks.

Run from any directory with python3 -I tools/check_exact_numbers.py. Scope paths
are relative to the repository root. The self-test reads only in-memory text.
"""

from __future__ import annotations

import argparse
import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEXEME = re.compile(
    r'(?P<line>//[^\n]*)|(?P<block>/\*)|(?P<raw>(?:br|cr|r)\#*")'
    r'|(?P<string>"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
    r"|(?P<identifier>[^\W\d]\w*)",
)
NUMBER = re.compile(
    r"(?P<identifier>[^\W\d]\w*)"
    r"|(?P<base>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu](?:8|16|32|64|128|size))?)"
    r"|(?P<number>[0-9][0-9_]*(?:\.(?![.\w])|\.[0-9][0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?)"
    r"|(?P<punctuation>\.\.=|\.\.|\S)",
)
MARK = re.compile(r"^(cited(?:-begin)?|exact-ok(?:-begin)?):\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    position = start + 2
    while position < len(text) and depth:
        if text.startswith("/*", position):
            depth += 1
            position += 2
        elif text.startswith("*/", position):
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def literal_end(text: str, match: re.Match[str]) -> int:
    """Find a raw string or nested comment terminator without inspecting its content."""
    if match.lastgroup == "block":
        return block_end(text, match.start())
    if match.lastgroup == "raw":
        terminator = '"' + "#" * match.group().count("#")
        end = text.find(terminator, match.end())
        return len(text) if end < 0 else end + len(terminator)
    return match.end()


def mask_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Blank comments and literals, preserving line positions and real line comments."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    position = 0
    line = 1
    while match := LEXEME.search(text, position):
        line += text[position : match.start()].count("\n")
        pieces.append(text[position : match.start()])
        end = literal_end(text, match)
        content = text[match.start() : end]
        if match.lastgroup == "line":
            comments[line] = content[2:].strip()
        if match.lastgroup == "identifier":
            pieces.append(content)
        else:
            pieces.append(re.sub(r"[^\n]", " ", content))
        line += content.count("\n")
        position = end
    pieces.append(text[position:])
    return "".join(pieces), comments


def is_exact(literal: str) -> bool:
    """Test the exact decimal denominator, without an intermediate binary float."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def decimal_literals(code: str) -> dict[int, list[str]]:
    """Return decimal tokens, excluding integers, tuple indices, ranges and methods."""
    literals: dict[int, list[str]] = {}
    previous = ""
    line = 1
    position = 0
    for match in NUMBER.finditer(code):
        line += code[position : match.start()].count("\n")
        position = match.end()
        token = match.group()
        if (
            match.lastgroup == "number"
            and previous != "."
            and not re.search(r"[iu](?:8|16|32|64|128|size)$", token)
            and ("." in token or "e" in token.lower() or token.endswith(("f32", "f64")))
        ):
            literals.setdefault(line, []).append(token)
        previous = token
    return literals


def line_marks(comment: str, active: set[str], where: str) -> tuple[bool, list[str]]:
    """Update citation/table regions and reject marks with an empty explanation."""
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
        return False, []
    match = MARK.fullmatch(comment)
    if match is None:
        return False, []
    name, reason = match.groups()
    if not reason.strip():
        return False, [f"{where}: mark {name}: needs text"]
    if name.endswith("-begin"):
        active.add(name.removesuffix("-begin"))
        return False, []
    return True, []


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal literals before unit tests."""
    code, comments = mask_noncode(text)
    literals = decimal_literals(code)
    active: set[str] = set()
    errors: list[str] = []
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        where = f"{filename}:{line}"
        previous_regions = active.copy()
        marked, mark_errors = line_marks(comments.get(line, ""), active, where)
        errors.extend(mark_errors)
        if marked or previous_regions & active:
            continue
        errors.extend(
            f"{where}: literal {literal} is not exact; use a fraction or mark"
            for literal in literals.get(line, [])
            if not is_exact(literal)
        )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List every required passing form plus lexical boundary regressions."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "3usize; 3isize; 3_u128; 3_i64; 0xff_u8; 0o7usize; 0b1isize",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        "pair.\n0.1",
        '"0.1"; // 0.1',
        "/* 0.1 /* 0.1 */ 0.1 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\''; '\\u{0030}'; b'0'",
        'r###"0.1 "# 0.2"###; br"0.3"; c"0.4"',
        '"// cited-begin: false"; 0.5',
        "/* // cited-begin: false */ 0.5",
        "1.; 1.evil(); 1..=2; 0x1e7_u64; value0_1; value1e7",
        "// exact-ok-begin: table generator\n0.3\n// exact-ok-end\n0.5",
        (
            "// cited-begin: source\n// exact-ok-begin: table\n0.3\n"
            "// exact-ok-end\n0.2\n// cited-end"
        ),
    )


def failing_cases() -> tuple[str, ...]:
    """List every required rejected form plus ignored-text and region regressions."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table\n0.3\n// exact-ok-end\n0.1",
        '"// cited: false"; 0.1',
        "/* // cited: false */ 0.1",
        'r#"#[cfg(test)]"#;\n0.1',
        "/*\n#[cfg(test)]\n*/\n0.1",
        "fn f<'a>(x: &'a f64) { let y = 0.1; }",
        "pair.0 + 0.1",
        "0.0..0.1",
        "0.0..=0.1",
        "0.0..\n0.1",
        "0.1; // cited-begin: source",
        "// cited-begin: source\n0.1; // cited-end",
    )


def self_test() -> None:
    """Check all required forms in memory, including exact diagnostic formatting."""
    for text in passing_cases():
        errors = check_text(text, "case.rs")
        if errors:
            raise AssertionError((text, errors))
    for text in failing_cases():
        if not check_text(text, "case.rs"):
            message = f"accepted inexact case: {text}"
            raise AssertionError(message)
    errors = check_text("fn f() {\n let x = 0.3333333333333333;\n}", "case.rs")
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if errors != [expected]:
        raise AssertionError(errors)
    print("check_exact_numbers self-test: ok")


def check_scope() -> list[str]:
    """Check each scope entry and fail if an entry is not a file."""
    errors: list[str] = []
    for entry in (ROOT / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = ROOT / entry
        if not path.is_file():
            errors.append(f"{entry}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main() -> int:
    """Run the isolated self-test or report scope errors with a nonzero status."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope()
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
