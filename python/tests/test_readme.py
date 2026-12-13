#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Keep the PyPI page (python/README.md) runnable and written for Python users."""

import ast
import os
import re
import runpy
import subprocess
import sys
import tomllib
from pathlib import Path

import pyrmathparaxial as rp
import pytest
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
DESCRIPTION_LIMIT = 120


def examples() -> list[tuple[str, str]]:
    """Pair every Python example with its immediately following output block."""
    blocks = re.findall(r"```(\w+)\n(.*?)```", README, re.DOTALL)
    pairs = []
    for index, (language, code) in enumerate(blocks):
        if language == "python":
            require(index + 1 < len(blocks), "Python example has no output")
            output_language, output = blocks[index + 1]
            require(output_language == "text", "Python example needs a text output block")
            pairs.append((code, output))
    require(bool(pairs), "no Python examples")
    return pairs


@pytest.mark.parametrize(("code", "output"), examples())
def test_example_prints_the_documented_output(code: str, output: str) -> None:
    """Given each README example, when run, then its output matches the next block."""
    environment = os.environ | {"PYTHONPATH": str(Path(rp.__file__).resolve().parents[1])}
    result = subprocess.run(  # Execute only the README example with this interpreter.
        [sys.executable, "-"],
        input=code,
        cwd=ROOT,
        env=environment,
        capture_output=True,
        check=True,
        text=True,
        timeout=10,
    )
    require(result.stdout == output, f"README example output differs:\n{result.stdout}")
    require(not result.stderr, result.stderr)


def test_sections_and_public_names() -> None:
    """Given the README, when read, then it has each section in order and each public name."""
    require(README.startswith("# pyrmathparaxial\n"), "wrong first line")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    expected = [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    require(headings == expected, f"wrong sections: {headings}")
    require("pip install pyrmathparaxial\n" in README, "missing pip command")
    stub = ast.parse((ROOT / "python/pyrmathparaxial/__init__.pyi").read_text())
    functions = [node for node in stub.body if isinstance(node, ast.FunctionDef)]
    sections = dict(
        re.findall(r"^### (\w+)\n(.*?)(?=^### |^## |\Z)", README, re.MULTILINE | re.DOTALL),
    )
    for function in functions:
        name = function.name
        require(name in sections, f"missing section {name}")
        section = sections[name]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            require(f"**{label}:**" in section, f"{name}: missing {label}")
        require(f"[`{name}`](#{name})" in README, f"missing index link {name}")
        require(f"`{name}_f32`" in section, f"missing f32 form {name}")
        signature = ast.unparse(function).split(":\n", 1)[0].removeprefix("def ")
        require(signature in section, f"wrong signature {name}")
        for argument in function.args.args:
            require(f"| `{argument.arg}` |" in section, f"{name}: missing input {argument.arg}")
        require("| Name | Type | Unit | Meaning | Limits |" in section, f"{name}: no input table")
        require("```python\n" in section, f"{name}: missing example")
    for name in rp.__all__:
        require(f"`{name.removesuffix('_f32')}`" in README, f"missing name {name}")


def test_readme_text_and_links() -> None:
    """Given the README, when searched, then links are absolute and no work text occurs."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    require(bool(links), "no links")
    anchors = {
        re.sub(r"[^a-z0-9_ -]", "", heading.lower()).replace(" ", "-")
        for heading in re.findall(r"^#{1,6} (.+)$", README, re.MULTILINE)
    }
    for link in links:
        if link.startswith("#"):
            require(link[1:] in anchors, f"broken page link: {link}")
        require(link.startswith(("https://", "#")), f"link is not absolute: {link}")
    require(re.search(r"^\[[^\]]+\]:|href=|src=", README, re.MULTILINE) is None, "other link form")
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(banned not in README, f"README contains {banned!r}")


def test_pyproject_uses_the_readme() -> None:
    """Given pyproject.toml, when read, then it names the README and the project links."""
    with (ROOT / "python/pyproject.toml").open("rb") as stream:
        project = tomllib.load(stream)["project"]
    require(project["readme"] == "README.md", "readme is not README.md")
    require(len(project["description"]) <= DESCRIPTION_LIMIT, "description is too long")
    keys = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    require(keys <= set(project["urls"]), "missing project URL")
    base = "https://github.com/ricemath/ricemath-paraxial"
    expected = {
        "Homepage": base,
        "Repository": base,
        "Issues": base + "/issues",
        "Documentation": base + "/blob/main/docs/python.md",
        "Changelog": base + "/blob/main/CHANGELOG.md",
    }
    for key, url in expected.items():
        require(project["urls"][key] == url, f"incorrect {key} URL")
    require(bool(project["keywords"]), "missing keywords")
    require(
        not any(c.startswith("License ::") for c in project["classifiers"]),
        "licence expression must not have a licence classifier",
    )


def test_shared_text_and_footer() -> None:
    """Given the page, when checked, then shared text is exact and the footer ends it."""
    checker = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    reference = (ROOT / "docs/pages/functions.md").read_text()
    faults = checker["check_page"](
        "python/README.md",
        README,
        checker["public_functions"](),
        reference,
    )
    require(not faults, str(faults))
    require(README.endswith(checker["FOOTER"] + checker["MARKER"] + "\n"), "wrong footer")
