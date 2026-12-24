# Copyright (c) 2026 Kevin J. Rice
"""MATLAB measured inputs (tests/features/paraxial_matlab.feature).

Each scenario runs the Octave tests in matlab/tests/test_measured.m against the built MEX file,
or reads docs/matlab.md or runs the generator check.
"""

import importlib
import json
import os
import pathlib
import shutil
import subprocess
import sys
from typing import Any

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
pytest.importorskip("pytest_bdd")
OCTAVE = shutil.which("octave")
MEX = ROOT / "target/matlab/ricemath_paraxial_mex.mex"
if not (OCTAVE and MEX.exists()):
    pytest.skip("Octave or the built MEX file is not available", allow_module_level=True)

_bdd = importlib.import_module("pytest_bdd")
given, scenarios, then, when = _bdd.given, _bdd.scenarios, _bdd.then, _bdd.when

scenarios("features/paraxial_matlab.feature")
Ctx = dict[str, Any]
SCRIPT = (
    "addpath('matlab/src','matlab/generated','target/matlab','matlab/tests');"
    "[p,n]=test('test_measured','quiet'); printf('RESULT %d %d\\n', p, n);"
)


# The child interpreter runs the command that the JSON argument holds and prints its output.
CHILD = """
import json, os, subprocess
a = json.loads(os.environ["RUN_ARGUMENT"])
r = subprocess.run(a["cmd"], cwd=a["cwd"], capture_output=True, text=True)
print(r.returncode)
print(r.stdout)
"""


def run_child(command: list[str]) -> tuple[int, str]:
    """Run a command through a child interpreter; return its status and output."""
    argument = json.dumps({"cmd": command, "cwd": str(ROOT)})
    done = subprocess.run(  # Execute only the fixed child text on stdin with this interpreter.
        [sys.executable, "-I", "-"],
        input=CHILD,
        env=os.environ | {"RUN_ARGUMENT": argument},
        capture_output=True,
        text=True,
        check=True,
    )
    status, _, output = done.stdout.partition("\n")
    return int(status), output


@pytest.fixture
def ctx() -> Ctx:
    """Share data between the steps of one scenario."""
    return {}


# New step: the built MEX file is the starting state of the MATLAB scenarios.
@given("the MATLAB gateway built against the C library")
def _gateway(ctx: Ctx) -> None:
    ctx["mex"] = MEX


# New step: the Octave suite of measured tests runs once per scenario.
@when("the Octave measured tests run")
def _run_octave(ctx: Ctx) -> None:
    _, output = run_child(
        [str(OCTAVE), "--no-gui", "--no-window-system", "--norc", "--quiet", "--eval", SCRIPT]
    )
    line = [x for x in output.splitlines() if x.startswith("RESULT")][-1].split()
    ctx["counts"] = (int(line[1]), int(line[2]))


# New step: passed equals total in the Octave test count.
@then("every Octave measured test passes")
def _all_pass(ctx: Ctx) -> None:
    passed, total = ctx["counts"]
    assert total > 0
    assert passed == total


# New step: the page is the starting state of the page scenario.
@given("the MATLAB page docs/matlab.md")
def _page(ctx: Ctx) -> None:
    ctx["page"] = (ROOT / "docs/matlab.md").read_text()


# New step: finds the headings that decide the order.
@when("its section order is read")
def _order(ctx: Ctx) -> None:
    page = ctx["page"]
    ctx["quick"] = page.index("## Quick start")
    ctx["measured"] = page.index("## Measured inputs")
    ctx["section"] = page[ctx["measured"] : page.index("## Errors")]


# New step: checks the order and the required statements of the measured section.
@then(
    "plain usage comes before the measured section and the measured section has the "
    "required statements"
)
def _statements(ctx: Ctx) -> None:
    assert ctx["quick"] < ctx["measured"]
    section = ctx["section"]
    for text in ("Plain calls do not change", "independent", "gradient", "cannot tell"):
        assert text in section
    assert "uncertain" not in ctx["page"][: ctx["measured"]].lower().replace("uncertain handle", "")


# New step: runs the generator in check mode.
@when("the MATLAB generator checks its files")
def _generator(ctx: Ctx) -> None:
    status, _ = run_child([sys.executable, "-I", "tools/matlab/gen_mex.py", "--check"])
    ctx["status"] = status


# New step: a zero exit status means every generated file is current.
@then("the generated files are current")
def _current(ctx: Ctx) -> None:
    assert ctx["status"] == 0


# The pytest-bdd decorators register the steps; __all__ marks each as used for dead-code checks.
__all__ = [
    "_all_pass",
    "_current",
    "_gateway",
    "_generator",
    "_order",
    "_page",
    "_run_octave",
    "_statements",
]
