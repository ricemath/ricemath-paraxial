# Copyright (c) 2026 Kevin J. Rice
"""Keep the worked examples page (docs/pages/examples.md) runnable in Python."""

import re
from pathlib import Path

from test_readme import run_example
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs/pages/examples.md"
SECTION = re.compile(r"^## (.+)$", re.MULTILINE)
PYTHON_BLOCK = re.compile(r"^```python\n(.*?)^```\n", re.DOTALL | re.MULTILINE)
RUST_BLOCK = re.compile(r"^```rust\n", re.MULTILINE)
RESULT_BLOCK = re.compile(r"^```text\n(.*?)^```\n", re.DOTALL | re.MULTILINE)


def split_examples(page: str) -> list[tuple[str, str]]:
    """Return (heading, body) for each example section of the page."""
    parts = SECTION.split(page)
    return list(zip(parts[1::2], parts[2::2], strict=True))


def test_examples_page_prints_the_documented_result() -> None:
    """Given docs/pages/examples.md, when each Python block runs, then it prints the page result."""
    if not (ROOT / "docs").is_dir():
        print("docs/ is not in this package; the examples page is not checked here")
        return
    require(PAGE.is_file(), "docs/ is present but docs/pages/examples.md is missing")
    examples = split_examples(PAGE.read_text(encoding="utf-8"))
    require(bool(examples), "the examples page has no example")
    for heading, body in examples:
        python = PYTHON_BLOCK.search(body)
        if python is None:
            require(
                not RUST_BLOCK.search(body),
                f"example '{heading}' has a Rust block and no Python block",
            )
            msg = f"example '{heading}' has no Python block"
            raise AssertionError(msg)
        result = RESULT_BLOCK.search(body, python.end())
        if result is None:
            msg = f"example '{heading}' has no result block"
            raise AssertionError(msg)
        code, expected = python.group(1), result.group(1)
        outcome = run_example(code)
        require(not outcome.stderr, f"example '{heading}' wrote to stderr: {outcome.stderr}")
        require(
            outcome.stdout == expected,
            f"example '{heading}': output differs\nexpected:\n{expected}\ngot:\n{outcome.stdout}",
        )
