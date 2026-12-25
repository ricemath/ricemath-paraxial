# Copyright (c) 2026 Kevin J. Rice
"""Ada uncertain forms of the first half (tests/features/ada_uncertain_first_half.feature).

The checks live in ada/tests/uncertain_check.adb (reference rows, correlation, the m2 limit,
value bits). This module builds that program and runs it; it skips without gnatmake.
"""

import pathlib
import shutil
import subprocess
import tempfile

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
pytest.importorskip("pytest_bdd")
if shutil.which("gnatmake") is None:
    pytest.skip("gnatmake is not installed", allow_module_level=True)
from pytest_bdd import given, scenarios, then, when  # noqa: E402

scenarios("features/ada_uncertain_first_half.feature")


@pytest.fixture(scope="module")
def ada_run() -> subprocess.CompletedProcess[str]:
    """Build and run uncertain_check once for all scenarios."""
    with tempfile.TemporaryDirectory() as tmp:
        build = subprocess.run(
            ["gnatmake", "-q", "-gnat2022", "-gnata", "-ffp-contract=off", "-O1", "-D", tmp,
             "-aIada/src", "-aIada/tests", "-o", f"{tmp}/uc", "ada/tests/uncertain_check.adb"],
            cwd=ROOT, capture_output=True, text=True, check=False, timeout=50,
        )
        assert build.returncode == 0, build.stdout + build.stderr
        return subprocess.run(
            [f"{tmp}/uc"], cwd=ROOT, capture_output=True, text=True, check=False, timeout=50
        )


@given("the reference data that the Ada tests use")
@given("a correlated case, a seam case and a near-limit case for first-half functions")
@given("the same input values")
def _() -> None:
    """The data is in tests/data/uncertain_reference.tsv and in uncertain_check.adb."""


@when("the Ada tests run each new form of the first half")
@when("the Ada tests run them")
@when("the plain call and the new uncertain form of each first-half function run")
def _(ada_run):  # noqa: ANN001
    """The program ran in the fixture."""


@then("the value, the standard deviation and the gradient agree with the reference")
@then("the variance includes the correlation and the notes are the same as those of the Rust core")
@then("the two values have the same bits")
def _(ada_run):  # noqa: ANN001
    assert ada_run.returncode == 0, ada_run.stdout
    assert "UNCERTAIN CHECK OK" in ada_run.stdout
