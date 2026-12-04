#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Keep the Python example, API index and documented C output synchronized."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_paraxial as rp
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Read the nonempty text block immediately following the example marker."""
    marker = f"<!-- expected output of {example} -->"
    require(document.count(marker) == 1, "missing or duplicate example marker")
    block = document.split(marker)[1]
    match = re.match(r"\s*```text\n([^`]+)```", block)
    if match is None:
        message = "missing nonempty output block"
        raise AssertionError(message)
    return match[1]


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text()
    expected = output_block(document, "python/examples/example.py")
    result = subprocess.run(  # Execute only the repository example with this interpreter.
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        check=True,
        text=True,
        timeout=10,
    )
    require(result.stdout == expected, "Python example output differs")
    require(not result.stderr, result.stderr)
    c_document = (ROOT / "docs/c-api.md").read_text()
    require(expected == output_block(c_document, "capi/examples/example.c"), "C output differs")


def test_document_sections_and_public_api() -> None:
    """Given the document, when inspected, then include every section and public API name."""
    document = (ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        require(f"## {section}\n" in document, f"missing section {section}")
    api = document.split("## API\n")[1].split("## Threads\n")[0]
    api = api.split("Every `ParaxialError`")[0]
    names = set(re.findall(r"^\| `([A-Za-z_0-9]+)` \|", api, re.MULTILINE))
    require(names == set(rp.__all__), "API tables differ from __all__")
