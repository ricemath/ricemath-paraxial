#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Keep the documents that the PyPI sidebar links to complete, linked and runnable."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pyrmathparaxial as rp
import pytest
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-paraxial/blob/main/"
DOCS = {
    "Install": "docs/python-install.md",
    "Wheels": "docs/python-wheels.md",
    "Python notes": "docs/python-notes.md",
}
RUNNABLE = ("docs/python-install.md", "docs/python-notes.md")


def read(path: str) -> str:
    """Read a repository file."""
    return (ROOT / path).read_text(encoding="utf-8")


def python_blocks() -> list[tuple[str, str]]:
    """Return each Python block that must run, with the name of its document."""
    return [
        (path, block)
        for path in RUNNABLE
        for block in re.findall(r"^```python\n(.*?)^```$", read(path), re.MULTILINE | re.DOTALL)
        if block.split("\n", 1)[0] != "# not run"
    ]


@pytest.mark.parametrize("path", DOCS.values())
def test_title_links_and_words(path: str) -> None:
    """Given a document, when read, then it has a title, good links and no work text."""
    text = read(path)
    require(text.startswith("# "), "no title")
    folder = (ROOT / path).parent
    # The pattern skips https links and anchors in the same page.
    links = re.findall(r"\]\((?!https://|#)([^)#]*)", text)
    broken = [link for link in links if not (folder / link).is_file()]
    require(not broken, f"broken links: {broken}")
    found = [word for word in ("factory-progress", "dev-0", "owner", "path/to/") if word in text]
    require(not found, f"{path} contains {found}")


def test_project_urls_and_readme_links() -> None:
    """Given pyproject.toml and the README, when read, then both link the documents."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    changelog = {"Changelog": "CHANGELOG.md"} if (ROOT / "CHANGELOG.md").is_file() else {}
    expected = DOCS | changelog
    for key, path in expected.items():
        require(urls.get(key) == BASE + path, f"wrong URL {key}")
    readme = read("python/README.md")
    for path in DOCS.values():
        require(f"]({BASE}{path})" in readme, f"README does not link {path}")


@pytest.mark.parametrize(("path", "block"), python_blocks())
def test_python_blocks_run(path: str, block: str) -> None:
    """Given a Python block of a document, when it runs, then it has no error."""
    # The child imports the same package as this test.
    environment = os.environ | {"PYTHONPATH": str(Path(rp.__file__).resolve().parents[1])}
    result = subprocess.run(  # Execute only the repository documents with this interpreter.
        [sys.executable, "-"],
        input=block,
        cwd=ROOT,
        env=environment,
        capture_output=True,
        check=False,
        text=True,
        timeout=10,
    )
    require(result.returncode == 0, f"{path}:\n{block}\n{result.stderr}")
