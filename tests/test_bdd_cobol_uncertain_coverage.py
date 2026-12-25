# Copyright (c) 2026 Kevin J. Rice
"""The COBOL coverage tool (tests/features/cobol_uncertain_coverage.feature)."""

import json
import pathlib
import shutil
import subprocess
import sys

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
TOOL = ROOT / "tools" / "cobol_uncertain_coverage.py"
bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

bdd.scenarios("features/cobol_uncertain_coverage.feature")

CHILD = """
import json, os, subprocess, sys
r = subprocess.run(json.loads(os.environ["RUN_ARGUMENT"]), capture_output=True, text=True)
sys.stdout.write(r.stdout)
sys.stderr.write(r.stderr)
sys.exit(r.returncode)
"""


def run(*args: str) -> subprocess.CompletedProcess[str]:
    """Run the tool; the caller owns the arguments."""
    return subprocess.run(  # Run only this interpreter on a fixed child text.
        [sys.executable, "-I", "-"],
        input=CHILD,
        env={"RUN_ARGUMENT": json.dumps([sys.executable, "-I", str(TOOL), *args])},
        capture_output=True,
        text=True,
        check=False,
    )


@pytest.fixture
def ctx() -> dict:
    """Shared state of one scenario."""
    return {}


@given("the real capi/include/ and cobol/")
def given_real(ctx: dict) -> None:
    """Use the tool defaults, which point to the real folders."""
    ctx["args"] = []


@given("a temporary copy of cobol/ with one -U form removed")
def given_copy(ctx: dict, tmp_path: pathlib.Path) -> None:
    """Copy cobol/ and delete the copybook of rayleigh_range there."""
    copy = tmp_path / "cobol"
    shutil.copytree(ROOT / "cobol", copy)
    (copy / "copybooks" / "RMPURAYLEIGHRANGE.cpy").unlink()
    ctx["args"] = ["--cobol", str(copy)]


@when("the COBOL coverage check runs")
def when_runs(ctx: dict) -> None:
    """Run the tool."""
    ctx["result"] = run(*ctx["args"])


@then('it passes and every exempt function has a reason that is not "not written yet"')
def then_passes(ctx: dict) -> None:
    """Exit code 0 and every reason in the exempt list is real."""
    r = ctx["result"]
    assert r.returncode == 0, r.stdout + r.stderr
    sys.path.insert(0, str(ROOT / "tools"))
    try:
        import cobol_uncertain_coverage as tool
    finally:
        sys.path.pop(0)
    for name, reason in tool.NO_COBOL_FORM.items():
        assert reason.strip() and "not written yet" not in reason.lower(), name


@then("it fails and names the function")
def then_fails(ctx: dict) -> None:
    """Exit code 1 and the name of the removed function."""
    r = ctx["result"]
    assert r.returncode == 1
    assert "missing: rayleigh_range\n" in r.stdout
    assert "missing: rayleigh_range_m2" not in r.stdout


STEPS = (given_real, given_copy, when_runs, then_passes, then_fails)
