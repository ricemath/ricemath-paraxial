# Copyright (c) 2026 Kevin J. Rice
"""User page of the Ada uncertainty forms (tests/features/ada_uncertain_docs.feature)."""

import importlib.util
import pathlib
import re
import shutil
import sys
import tempfile
import types

import pytest
from test_bdd_ada_uncertain_first_half import run_child

ROOT = pathlib.Path(__file__).resolve().parents[1]
bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

bdd.scenarios("features/ada_uncertain_docs.feature")
PAGE = ROOT / "docs" / "ada.md"


def load_tool(path: pathlib.Path) -> types.ModuleType:
    """Import the coverage tool by path."""
    spec = importlib.util.spec_from_file_location("ada_uncertain_coverage", path)
    assert spec
    assert spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@pytest.fixture
def ctx() -> dict:
    """Shared state of one scenario."""
    return {}


@given("docs/ada.md")
def _given_page(ctx: dict) -> None:
    """Read the page."""
    ctx["page"] = PAGE.read_text(encoding="utf-8")


@when("the test compares it with the Ada functions that have an uncertainty form")
def _when_compare(ctx: dict) -> None:
    """Get the names from the C header through the coverage tool."""
    tool = load_tool(ROOT / "tools" / "ada_uncertain_coverage.py")
    ctx["names"] = tool.c_functions(ROOT / "capi" / "include")


@then("the page names each function")
def _then_names(ctx: dict) -> None:
    """Each Ada name is in the section about uncertainty."""
    page = ctx["page"]
    section = page[page.index("## Numbers with an uncertainty") : page.index("## Release notes")]
    missing = [
        n
        for n in ctx["names"]
        if "`" + "_".join(w.capitalize() for w in n.split("_")) + "`" not in section
    ]
    assert not missing


@given("the example of a plain call and the example with an uncertainty in docs/ada.md")
def _given_examples(ctx: dict) -> None:
    """Take the two marked code blocks."""
    page = PAGE.read_text(encoding="utf-8")
    blocks = re.findall(r"<!-- uncertain example[^>]*-->\n```ada\n(.*?)```", page, re.DOTALL)
    assert len(blocks) == 2
    ctx["blocks"] = blocks


@when("the test compiles and runs them against the library")
def _when_run(ctx: dict) -> None:
    """Compile each block with gnatmake against ada/src and run it."""
    if shutil.which("gnatmake") is None:
        pytest.skip("gnatmake is not installed")
    results = []
    with tempfile.TemporaryDirectory() as tmp:
        for block in ctx["blocks"]:
            found = re.search(r"procedure (\w+)", block)
            assert found
            name = found.group(1).lower()
            (pathlib.Path(tmp) / f"{name}.adb").write_text(block, encoding="utf-8")
            build = run_child(
                [
                    "gnatmake",
                    "-q",
                    "-gnat2022",
                    "-D",
                    tmp,
                    f"-aI{ROOT / 'ada/src'}",
                    "-o",
                    f"{tmp}/{name}",
                    f"{tmp}/{name}.adb",
                ]
            )
            results.extend((build, run_child([f"{tmp}/{name}"])))
    ctx["results"] = results


@then("the two examples exit 0")
def _then_run(ctx: dict) -> None:
    """Build and run codes are 0."""
    for r in ctx["results"]:
        assert r.returncode == 0, r.stdout + r.stderr


@given("the committed pages in docs/pages/")
def _given_pages(ctx: dict) -> None:
    """Leave the pages to the page check."""


@when("the page check runs again")
def _when_pages(ctx: dict) -> None:
    """Run the page check of the gate."""
    ctx["result"] = run_child([sys.executable, "-I", "tools/check_pages.py"])


@then("the pages are current and the check exits 0")
def _then_pages(ctx: dict) -> None:
    """Exit code 0."""
    r = ctx["result"]
    assert r.returncode == 0, r.stdout + r.stderr


# Steps are registered by their decorators; this tuple is the use of each name.
assert all(
    callable(step)
    for step in (
        _given_page,
        _when_compare,
        _then_names,
        _given_examples,
        _when_run,
        _then_run,
        _given_pages,
        _when_pages,
        _then_pages,
    )
)
