# Copyright (c) 2026 Kevin J. Rice
"""Keep the PyPI page (python/README.md) runnable and written for Python users."""

import os
import re
import subprocess
import sys
import textwrap
import tomllib
from pathlib import Path

import pyrmathparaxial as rp
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
DESCRIPTION_LIMIT = 120
EXAMPLE_PAIR = re.compile(
    r"^( *)```python\n((?:(?!^\1```)[\s\S])*)^\1```\n\n\1```text\n(.*?)^\1```\n",
    re.DOTALL | re.MULTILINE,
)
FUNCTIONS = {n.removesuffix("_f32") for n in rp.__all__ if n[0].islower()}
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")


def run_example(code: str) -> subprocess.CompletedProcess[str]:
    """Run one page example with this interpreter and the package under test."""
    # The child imports the same package as this test.
    environment = os.environ | {"PYTHONPATH": str(Path(rp.__file__).resolve().parents[1])}
    return subprocess.run(  # Execute only a README example with this interpreter.
        [sys.executable, "-"],
        input=code,
        cwd=ROOT,
        env=environment,
        capture_output=True,
        check=True,
        text=True,
        timeout=10,
    )


def test_every_example_prints_the_documented_output() -> None:
    """Given the README, when each example runs, then it prints the block after it."""
    pairs = EXAMPLE_PAIR.findall(README)
    require(len(pairs) >= len(FUNCTIONS), f"too few examples: {len(pairs)}")
    for _indent, raw_code, raw_expected in pairs:
        code, expected = (textwrap.dedent(text) for text in (raw_code, raw_expected))
        result = run_example(code)
        require(result.stdout == expected, f"output differs for:\n{code}\n{result.stdout}")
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
    require("import pyrmathparaxial as rp\n" in README, "missing import line")
    require(README.rstrip().endswith("<!-- user-page -->"), "missing page marker")
    for name in rp.__all__:
        base = name.removesuffix("_f32")
        if base[0].islower():
            require(f"#### `{base}`\n" in README, f"missing section {name}")
            require(f"(#{base})" in README, f"missing index link {name}")


def test_each_function_section_has_each_field() -> None:
    """Given each function section, when read, then it has every field in order."""
    parts = re.split(r"^#### `(\w+)`\n", README, flags=re.MULTILINE)[1:]
    names = parts[0::2]
    require(set(names) == FUNCTIONS, "function sections differ from the public functions")
    for name, raw_body in zip(names, parts[1::2], strict=True):
        body = raw_body.split("\n## ", 1)[0].split("\n### ", 1)[0]
        positions = [body.find(f"**{field}:**") for field in FIELDS]
        require(all(p >= 0 for p in positions), f"{name}: a field is missing")
        require(positions == sorted(positions), f"{name}: fields are not in order")
        require(f"rp.{name}_f32" in body, f"{name}: no _f32 form named")


def test_readme_text_and_links() -> None:
    """Given the README, when searched, then links are absolute or in the page."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    require(bool(links), "no links")
    anchors = set(re.findall(r"^#+ `?([\w ]+?)`?$", README, re.MULTILINE))
    for link in links:
        if link.startswith("#"):
            target = link[1:].replace("-", " ")
            require(target in {a.lower() for a in anchors}, f"broken page link: {link}")
        else:
            require(link.startswith("https://"), f"link is not absolute: {link}")
    require(re.search(r"^\[[^\]]+\]:|href=|src=", README, re.MULTILINE) is None, "other link form")
    for banned in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        require(banned not in README, f"README contains {banned!r}")
    for needed in ("justanyone.com", "Copyright (c) 2026", "LICENSE-MIT", "LICENSE-APACHE"):
        require(needed in README, f"README misses {needed!r}")


def test_pyproject_uses_the_readme() -> None:
    """Given pyproject.toml, when read, then it names the README and the project links."""
    with (ROOT / "python/pyproject.toml").open("rb") as stream:
        project = tomllib.load(stream)["project"]
    require(project["readme"] == "README.md", "readme is not README.md")
    require(len(project["description"]) <= DESCRIPTION_LIMIT, "description is too long")
    keys = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    require(keys <= set(project["urls"]), "missing project URL")
    require(
        not any(c.startswith("License ::") for c in project["classifiers"]),
        "licence classifier with a licence expression",
    )
