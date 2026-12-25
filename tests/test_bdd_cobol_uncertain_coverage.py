# Copyright (c) 2026 Kevin J. Rice
"""The COBOL coverage tool (tests/features/cobol_uncertain_coverage.feature)."""

import importlib.util
import pathlib
import shutil
from types import ModuleType

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
TOOL = ROOT / "tools" / "cobol_uncertain_coverage.py"
bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

bdd.scenarios("features/cobol_uncertain_coverage.feature")


def _tool() -> ModuleType:
    """Load the coverage tool by path."""
    spec = importlib.util.spec_from_file_location("cobol_uncertain_coverage", TOOL)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@pytest.fixture
def ctx() -> dict:
    """Return the shared state of one scenario."""
    return {}


@given("the real capi/include/ and cobol/")
def _given_real(ctx: dict) -> None:
    """Use the tool defaults, which point to the real folders."""
    ctx["cobol"] = ROOT / "cobol"


@given("a temporary copy of cobol/ with one -U form removed")
def _given_copy(ctx: dict, tmp_path: pathlib.Path) -> None:
    """Copy cobol/ and delete the copybook of rayleigh_range there."""
    copy = tmp_path / "cobol"
    shutil.copytree(ROOT / "cobol", copy)
    (copy / "copybooks" / "RMPURAYLEIGHRANGE.cpy").unlink()
    ctx["cobol"] = copy


@when("the COBOL coverage check runs")
def _when_runs(ctx: dict) -> None:
    """Run the tool."""
    ctx["result"] = _tool().missing(ROOT / "capi" / "include", ctx["cobol"])


@then('it passes and every exempt function has a reason that is not "not written yet"')
def _then_passes(ctx: dict) -> None:
    """Nothing is missing and every reason in the exempt list is real."""
    total, lacking = ctx["result"]
    assert total
    assert not lacking, lacking
    for name, reason in _tool().NO_COBOL_FORM.items():
        assert reason.strip(), name
        assert "not written yet" not in reason.lower(), name


@then("it fails and names the function")
def _then_fails(ctx: dict) -> None:
    """Check that the removed function is named, and only it."""
    _, lacking = ctx["result"]
    assert lacking == ["rayleigh_range"], lacking
