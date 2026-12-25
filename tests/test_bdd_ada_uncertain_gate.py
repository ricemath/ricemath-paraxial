# Copyright (c) 2026 Kevin J. Rice
"""Gate and coverage test of the Ada uncertainty forms (feature: ada_uncertain_gate)."""

import importlib.util
import pathlib
import re
import shutil
import sys
import types

import pytest
from test_bdd_ada_uncertain_first_half import run_child

ROOT = pathlib.Path(__file__).resolve().parents[1]
bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

bdd.scenarios("features/ada_uncertain_gate.feature")
TOOL = ROOT / "tools" / "ada_uncertain_coverage.py"


@pytest.fixture
def ctx() -> dict:
    """Shared state of one scenario."""
    return {}


def load_tool() -> types.ModuleType:
    """Import the coverage tool by path."""
    spec = importlib.util.spec_from_file_location("ada_uncertain_coverage", TOOL)
    assert spec
    assert spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@given("the real capi/include/ and ada/")
def _given_real(ctx: dict) -> None:
    """Step reuse: the tool defaults point to the real folders."""


@when("the coverage test runs on the real folders")
def _when_real(ctx: dict) -> None:
    """Run the tool with no option."""
    ctx["result"] = run_child([sys.executable, "-I", str(TOOL)])


@then(
    "it passes and each function with an uncertainty form in the C header has one in ada/ "
    "or is in the reasoned list"
)
def _then_real(ctx: dict) -> None:
    """Exit code 0 and no missing line."""
    r = ctx["result"]
    assert r.returncode == 0, r.stdout + r.stderr
    assert "missing:" not in r.stdout


@given("a temporary copy of the Ada sources with one uncertainty form removed")
def _given_copy(ctx: dict, tmp_path: pathlib.Path) -> None:
    """Copy ada/src and turn the Measured parameters of Thin_Lens_Seidel into another type."""
    tool = load_tool()
    copy = tmp_path / "src"
    shutil.copytree(ROOT / "ada" / "src", copy)
    target = "thin_lens_seidel"
    changed = 0
    for spec in copy.rglob("*.ads"):
        text = spec.read_text(encoding="utf-8")

        def cut(match: re.Match) -> str:
            nonlocal changed
            if match.group(1).lower() != target:
                return match.group(0)
            changed += 1
            return match.group(0).replace("Measured", "Removed_Form")

        spec.write_text(tool.ADA_DECL.sub(cut, text), encoding="utf-8")
    assert changed > 0
    ctx["copy"], ctx["target"] = copy, target


@when("the coverage test runs on the copy")
def _when_copy(ctx: dict) -> None:
    """Run the tool on the copy; the real ada/ tree is not touched."""
    ctx["result"] = run_child([sys.executable, "-I", str(TOOL), "--ada", str(ctx["copy"])])


@then("it fails and prints the name of the removed function")
def _then_copy(ctx: dict) -> None:
    """Exit code is not 0 and the name is printed."""
    r = ctx["result"]
    assert r.returncode != 0
    assert f"missing: {ctx['target']}" in r.stdout


@given("tools/gate.sh")
def _given_gate(ctx: dict) -> None:
    """Take the lines of the coverage step of the gate."""
    text = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    match = re.search(r'step "Ada: every uncertainty form[^\n]*\n(.*?)\n\n', text, re.DOTALL)
    assert match, "coverage step missing in tools/gate.sh"
    ctx["step"] = match.group(1)
    assert "ada_uncertain_coverage.py" in ctx["step"]


@when("its coverage step gets a failure from the coverage test")
def _when_gate(ctx: dict) -> None:
    """Run the step lines in bash with a python3 that fails, and the gate's fail function."""
    script = (
        'fail() { echo "gate: ERROR: $*" >&2; exit 1; }\n'
        "python3() { return 1; }\n" + ctx["step"] + "\necho GATE GREEN\n"
    )
    ctx["result"] = run_child(["bash", "-c", script])


@then("the step gives an exit code that is not 0 and GATE GREEN is not printed")
def _then_gate(ctx: dict) -> None:
    """Check that the step stops the script."""
    r = ctx["result"]
    assert r.returncode != 0
    assert "GATE GREEN" not in r.stdout


# Steps are registered by their decorators; this tuple is the use of each name.
assert all(
    callable(step)
    for step in (
        _given_real,
        _when_real,
        _then_real,
        _given_copy,
        _when_copy,
        _then_copy,
        _given_gate,
        _when_gate,
        _then_gate,
    )
)
