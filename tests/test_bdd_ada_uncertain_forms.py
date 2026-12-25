# Copyright (c) 2026 Kevin J. Rice
"""Ada uncertain forms a to m (tests/features/ada_uncertain_forms.feature).

The names come from the output of tools/ada_uncertain_coverage.py and the first-letter rule;
no name is stored here. The reference replay is in ada/tests/uncertain_check.adb.
"""

import importlib.util
import pathlib
import shutil
import subprocess
import sys
import tempfile
from types import ModuleType

import pytest
from test_bdd_ada_uncertain_first_half import run_child

ROOT = pathlib.Path(__file__).resolve().parents[1]

bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

bdd.scenarios("features/ada_uncertain_forms.feature")


def _tool() -> ModuleType:
    """Load tools/ada_uncertain_coverage.py as a module."""
    spec = importlib.util.spec_from_file_location(
        "ada_uncertain_coverage", ROOT / "tools" / "ada_uncertain_coverage.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@pytest.fixture(scope="module")
def tool_output() -> subprocess.CompletedProcess[str]:
    """Run the coverage tool with no --half option."""
    return run_child([sys.executable, "-I", "tools/ada_uncertain_coverage.py"])


@pytest.fixture(scope="module")
def ada_run() -> subprocess.CompletedProcess[str]:
    """Build and run uncertain_check once; skip without gnatmake."""
    if shutil.which("gnatmake") is None:
        pytest.skip("gnatmake is not installed")
    with tempfile.TemporaryDirectory() as tmp:
        build = run_child(
            [
                "gnatmake",
                "-q",
                "-gnat2022",
                "-gnata",
                "-ffp-contract=off",
                "-O1",
                "-D",
                tmp,
                "-aIada/src",
                "-aIada/tests",
                "-o",
                f"{tmp}/uc",
                "ada/tests/uncertain_check.adb",
            ]
        )
        assert build.returncode == 0, build.stdout + build.stderr
        return run_child([f"{tmp}/uc"])


@given("the real capi/include/ and ada/")
@given("each new Ada form for a name a to m")
@given("each new Ada form for a name n to z")
@given("the plain Ada call of each function that got a new form")
@given("the exception list of tools/ada_uncertain_coverage.py")
def step_given() -> None:
    """Use the repository files as inputs."""


@when("tools/ada_uncertain_coverage.py runs with no --half option")
@when("the Ada check runs it on the rows of tests/data/uncertain_reference.tsv")
@when("the Ada check calls it with the reference inputs")
@when("the test reads it")
def step_when() -> None:
    """Leave the run to the fixture of the Then step."""


@then("it prints no missing name whose first letter is a to m")
def step_then_names(tool_output: subprocess.CompletedProcess[str]) -> None:
    """Check that no printed missing name starts with a letter from a to m."""
    missing = [
        line.split(":", 1)[1].strip()
        for line in tool_output.stdout.splitlines()
        if line.startswith("missing:")
    ]
    assert [n for n in missing if "a" <= n[0] <= "m"] == []


@then("the value and the uncertainty agree with the reference")
@then("the signature, the result bits and the errors are the same as before the change")
def step_then_ada(ada_run: subprocess.CompletedProcess[str]) -> None:
    """Check that the Ada check ends with its success line."""
    assert ada_run.returncode == 0, ada_run.stdout
    assert "UNCERTAIN CHECK OK" in ada_run.stdout


@then("it prints no missing name and exits 0")
def step_then_all_present(tool_output: subprocess.CompletedProcess[str]) -> None:
    """Check that the coverage tool exits 0 and prints no missing line."""
    assert tool_output.returncode == 0, tool_output.stdout
    assert "missing:" not in tool_output.stdout


@then('each entry has a reason and no reason is "not written yet"')
def step_then_reasons() -> None:
    """Check that each exception entry has a non-empty reason that is not 'not written yet'."""
    table = _tool().NO_ADA_FORM
    for name, reason in table.items():
        assert reason.strip(), name
        assert "not written yet" not in reason.lower(), name


def test_steps_are_callable() -> None:
    """Check that each step function is defined and callable."""
    steps = (
        step_given,
        step_when,
        step_then_names,
        step_then_ada,
        step_then_all_present,
        step_then_reasons,
    )
    assert all(callable(step) for step in steps)
