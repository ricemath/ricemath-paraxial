# Copyright (c) 2026 Kevin J. Rice
"""Keep the Python blocks of the worked examples page (docs/pages/examples.md) runnable."""

import os
import re
import subprocess
import sys
import textwrap
from pathlib import Path

import pyrmathparaxial as rp
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
PAGE_PATH = ROOT / "docs/pages/examples.md"
HEADING = re.compile(r"^## (.+)$", re.MULTILINE)
PYTHON_BLOCK = re.compile(r"^```python\n(.*?)^```\n", re.DOTALL | re.MULTILINE)
RUST_BLOCK = re.compile(r"^```rust\n", re.MULTILINE)
TEXT_BLOCK = re.compile(r"^```text\n(.*?)^```\n", re.DOTALL | re.MULTILINE)


def run_example(code: str) -> subprocess.CompletedProcess[str]:
    """Run one page example with this interpreter and the package under test."""
    # The child imports the same package as this test.
    environment = os.environ | {"PYTHONPATH": str(Path(rp.__file__).resolve().parents[1])}
    return subprocess.run(  # Execute only a worked-example block with this interpreter.
        [sys.executable, "-"],
        input=code,
        cwd=ROOT,
        env=environment,
        capture_output=True,
        check=True,
        text=True,
        timeout=10,
    )


def split_examples(page: str) -> list[tuple[str, str]]:
    """Return (heading, body) for each example of the page, in order."""
    parts = HEADING.split(page)
    return [(parts[i].strip(), parts[i + 1]) for i in range(1, len(parts), 2)]


def test_every_example_prints_the_page_result() -> None:
    """Given the worked examples page, when each Python block runs, then it prints its result."""
    if not (ROOT / "docs").is_dir():
        sys.stdout.write("docs/ is not in this package; the worked examples page is not checked\n")
        return
    require(PAGE_PATH.is_file(), "docs/ is present but docs/pages/examples.md is missing")
    examples = split_examples(PAGE_PATH.read_text(encoding="utf-8"))
    require(bool(examples), "the worked examples page has no example")
    for heading, body in examples:
        python_blocks = PYTHON_BLOCK.findall(body)
        require(
            not (RUST_BLOCK.search(body) and not python_blocks),
            f"example '{heading}' has a Rust block and no Python block",
        )
        require(len(python_blocks) == 1, f"example '{heading}' needs one Python block")
        results = TEXT_BLOCK.findall(body)
        require(len(results) == 1, f"example '{heading}' needs one result block")
        code = textwrap.dedent(python_blocks[0])
        expected = textwrap.dedent(results[0])
        result = run_example(code)
        require(
            result.stdout == expected,
            f"example '{heading}': printed text differs from the page result:\n{result.stdout}",
        )
        require(not result.stderr, f"example '{heading}': {result.stderr}")
