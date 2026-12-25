# Copyright (c) 2026 Kevin J. Rice
"""Ada uncertain forms of the second half (tests/features/ada_uncertain_second_half.feature).

The checks live in ada/tests/uncertain_check.adb (reference rows, correlation, the m2 limit,
value bits). This module builds that program and runs it; it skips without gnatmake.
"""

import importlib.util
import pathlib
import shutil
import subprocess
import sys

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
if shutil.which("gnatmake") is None:
    pytest.skip("gnatmake is not installed", allow_module_level=True)
bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

first = importlib.import_module("test_bdd_ada_uncertain_first_half")

ada_run = first.ada_run
run_child = first.run_child

bdd.scenarios("features/ada_uncertain_second_half.feature")


@given("the real capi/include/ and ada/")
@given("the list of functions that cannot have an Ada form")
@given("the reference data that the Ada tests use")
@given("a correlated case, a seam case and a near-limit case for second-half functions")
@given("the same input values")
def step_given() -> None:
    """Note that the data is in capi/include/, the reference tsv and uncertain_check.adb."""


@when(
    "tools/ada_uncertain_coverage.py runs with no --half option",
    target_fixture="coverage",
)
def step_when_coverage() -> subprocess.CompletedProcess[str]:
    """Run the coverage tool with no option."""
    return run_child([sys.executable, "tools/ada_uncertain_coverage.py"])


@when("the test reads it")
def step_when_read() -> None:
    """Note that the list is read in the then step."""


@when("the Ada tests run each new form of the second half")
@when("the Ada tests run them")
@when("the plain call and the new uncertain form of each second-half function run")
def step_when(request: pytest.FixtureRequest) -> None:
    """Run the Ada program through the fixture."""
    request.getfixturevalue("ada_run")


@then("its exit code is 0 and it prints no missing function")
def step_then_coverage(coverage: subprocess.CompletedProcess[str]) -> None:
    """Check the exit code and that no function is listed as missing."""
    assert coverage.returncode == 0, coverage.stdout
    assert "missing:" not in coverage.stdout


@then(
    "each entry names a function that is in the C header and has a reason that is not empty "
    'and is not "Not written yet"'
)
def step_then_reasons() -> None:
    """Check each exception of the tool against the C list and its reason."""
    path = ROOT / "tools" / "ada_uncertain_coverage.py"
    spec = importlib.util.spec_from_file_location("coverage_tool", path)
    assert spec is not None
    assert spec.loader is not None
    tool = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tool)
    names = tool.c_functions(ROOT / "capi" / "include")
    for name, reason in tool.NO_ADA_FORM.items():
        assert name in names, name
        assert reason.strip(), name
        assert "not written yet" not in reason.lower(), name


@then("the value, the standard deviation and the gradient agree with the reference")
@then("the variance includes the correlation and the notes are the same as those of the Rust core")
@then("the two values have the same bits")
def step_then(request: pytest.FixtureRequest) -> None:
    """Check the exit code and the final line of the Ada program."""
    result = request.getfixturevalue("ada_run")
    assert result.returncode == 0, result.stdout
    assert "UNCERTAIN CHECK OK" in result.stdout


# Steps are registered by their decorators; this tuple is the use of each name.
STEPS = (
    step_given,
    step_when_coverage,
    step_when_read,
    step_when,
    step_then_coverage,
    step_then_reasons,
    step_then,
)
