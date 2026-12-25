# Copyright (c) 2026 Kevin J. Rice
"""Ada uncertain forms of the second half (tests/features/ada_uncertain_second_half.feature).

The checks live in ada/tests/uncertain_check.adb (reference rows, correlation, the m2 limit,
value bits). This module builds that program and runs it; it skips without gnatmake.
"""

import importlib.util
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
if shutil.which("gnatmake") is None:
    pytest.skip("gnatmake is not installed", allow_module_level=True)
bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

bdd.scenarios("features/ada_uncertain_second_half.feature")


CHILD = """
import json, os, subprocess, sys
a = json.loads(os.environ["RUN_ARGUMENT"])
r = subprocess.run(a["cmd"], cwd=a["cwd"], capture_output=True, text=True, timeout=50)
sys.stdout.write(r.stdout)
sys.stderr.write(r.stderr)
sys.exit(r.returncode)
"""


def run_child(command: list[str]) -> subprocess.CompletedProcess[str]:
    """Run a command through a child interpreter and return the result."""
    argument = json.dumps({"cmd": command, "cwd": str(ROOT)})
    return subprocess.run(  # Run only this interpreter on a fixed child text.
        [sys.executable, "-I", "-"],
        input=CHILD,
        env={"RUN_ARGUMENT": argument},
        capture_output=True,
        text=True,
        check=False,
        timeout=100,
    )


@pytest.fixture(scope="module")
def ada_run() -> subprocess.CompletedProcess[str]:
    """Build and run uncertain_check once for all scenarios."""
    with tempfile.TemporaryDirectory() as tmp:
        build = run_child(
            ["gnatmake", "-q", "-gnat2022", "-gnata", "-ffp-contract=off", "-O1", "-D", tmp,
             "-aIada/src", "-aIada/tests", "-o", f"{tmp}/uc", "ada/tests/uncertain_check.adb"]
        )
        assert build.returncode == 0, build.stdout + build.stderr
        return run_child([f"{tmp}/uc"])


@given("the real capi/include/ and ada/")
@given("the list of functions that cannot have an Ada form")
@given("the reference data that the Ada tests use")
@given("a correlated case, a seam case and a near-limit case for second-half functions")
@given("the same input values")
def step_given() -> None:
    """Note that the data is in capi/include/, tests/data/uncertain_reference.tsv and uncertain_check.adb."""


@when("tools/ada_uncertain_coverage.py runs with no --half option", target_fixture="coverage")
def step_when_coverage() -> subprocess.CompletedProcess[str]:
    """Run the coverage tool with no option."""
    return run_child([sys.executable, "tools/ada_uncertain_coverage.py"])


@when("the test reads it")
def step_when_read() -> None:
    """Note that the list is read in the then step."""


@when("the Ada tests run each new form of the second half")
@when("the Ada tests run them")
@when("the plain call and the new uncertain form of each second-half function run")
def step_when(ada_run: subprocess.CompletedProcess[str]) -> None:
    """Note that the program ran in the fixture."""


@then("its exit code is 0 and it prints no missing function")
def step_then_coverage(coverage: subprocess.CompletedProcess[str]) -> None:
    """Check the exit code and that no function is listed as missing."""
    assert coverage.returncode == 0, coverage.stdout
    assert "missing:" not in coverage.stdout


@then(
    'each entry names a function that is in the C header and has a reason that is not empty and is not "Not written yet"'
)
def step_then_reasons() -> None:
    """Check each exception of the tool against the C list and its reason."""
    spec = importlib.util.spec_from_file_location("coverage_tool", ROOT / "tools" / "ada_uncertain_coverage.py")
    assert spec is not None and spec.loader is not None
    tool = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tool)
    names = tool.c_functions(ROOT / "capi" / "include")
    for name, reason in tool.NO_ADA_FORM.items():
        assert name in names, name
        assert reason.strip() and "not written yet" not in reason.lower(), name


@then("the value, the standard deviation and the gradient agree with the reference")
@then("the variance includes the correlation and the notes are the same as those of the Rust core")
@then("the two values have the same bits")
def step_then(ada_run: subprocess.CompletedProcess[str]) -> None:
    """Check the exit code and the final line of the Ada program."""
    assert ada_run.returncode == 0, ada_run.stdout
    assert "UNCERTAIN CHECK OK" in ada_run.stdout


# Steps are registered by their decorators; this tuple is the use of each name.
STEPS = (step_given, step_when_coverage, step_when_read, step_when, step_then_coverage, step_then_reasons, step_then)
