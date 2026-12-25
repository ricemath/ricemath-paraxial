# Copyright (c) 2026 Kevin J. Rice
"""The Go coverage test (tests/features/go_uncertain_coverage.feature)."""

import importlib.util
import pathlib
import shutil
import subprocess
import sys

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
TOOL = ROOT / "tools" / "go_uncertain_coverage.py"
bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

bdd.scenarios("features/go_uncertain_coverage.feature")


def run(*args: str) -> subprocess.CompletedProcess[str]:
    """Run the tool with this interpreter in isolated mode."""
    return subprocess.run(  # Fixed interpreter and tool path.
        [sys.executable, "-I", str(TOOL), *args], capture_output=True, text=True, check=False
    )


def load():
    """Import the tool module by path."""
    spec = importlib.util.spec_from_file_location("go_uncertain_coverage", TOOL)
    assert spec is not None and spec.loader is not None
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


@pytest.fixture
def ctx() -> dict:
    """Shared state of one scenario."""
    return {}


@given("the real capi/include/ and go/")
def given_real(ctx: dict) -> None:
    """Use the tool defaults."""
    ctx["args"] = []


@when("tools/go_uncertain_coverage.py runs")
def when_runs(ctx: dict) -> None:
    """Run on the real folders."""
    ctx["result"] = run(*ctx["args"])


@then("its exit code is 0 and each function has a U form and a Propagate form or a reason")
def then_ok(ctx: dict) -> None:
    """The real tree passes."""
    assert ctx["result"].returncode == 0, ctx["result"].stdout


@given("a temporary copy of go/ with one U form removed")
def given_copy(tmp_path: pathlib.Path, ctx: dict) -> None:
    """Copy go/ and rename one exported U function (new feature step)."""
    dest = tmp_path / "go"
    dest.mkdir()
    for src in (ROOT / "go").glob("*.go"):
        if not src.name.endswith("_test.go"):
            shutil.copy(src, dest / src.name)
    for src in dest.glob("*.go"):
        text = src.read_text(encoding="utf-8")
        if "func RayleighRangeU[" in text:
            src.write_text(text.replace("func RayleighRangeU[", "func rayleighRangeHidden["))
    ctx["args"] = ["--go", str(dest)]


@when("tools/go_uncertain_coverage.py runs on the copy")
def when_runs_copy(ctx: dict) -> None:
    """Run on the copy; the real go/ stays unchanged."""
    ctx["result"] = run(*ctx["args"])


@then("it fails and names the missing function")
def then_named(ctx: dict) -> None:
    """The removed form is named."""
    assert ctx["result"].returncode == 1
    assert "missing: RayleighRangeU" in ctx["result"].stdout


@given('the reasoned list with an empty reason or the reason "not written yet"')
def given_reasons(ctx: dict) -> None:
    """Two weak reasons (new feature step)."""
    ctx["reasons"] = {"a": "", "b": "Not written yet"}


@when("the reasons are checked")
def when_checked(ctx: dict) -> None:
    """Check the weak reasons with the tool function."""
    ctx["bad"] = load().bad_reasons(ctx["reasons"])


@then("the coverage test fails")
def then_bad(ctx: dict) -> None:
    """Both weak reasons are found; a real reason is not."""
    assert ctx["bad"] == ["a", "b"]
    assert load().bad_reasons({"c": "takes a slice of slices"}) == []


@given("tools/gate.sh and CHANGELOG.md")
def given_files(ctx: dict) -> None:
    """Read both files (new feature step)."""
    ctx["gate"] = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    ctx["log"] = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")


@when("they are read")
def when_read(ctx: dict) -> None:
    """Nothing to run."""


@then("the gate runs the coverage test and the changelog has a line for the Go uncertainty forms")
def then_gate(ctx: dict) -> None:
    """Gate calls the tool; the last gate line stays."""
    assert "tools/go_uncertain_coverage.py" in ctx["gate"]
    assert "GATE GREEN" in ctx["gate"].strip().splitlines()[-1]
    assert "Go uncertainty coverage" in ctx["log"]


# Step functions are used by pytest-bdd through the decorators above.
STEPS = (given_real, when_runs, then_ok, given_copy, when_runs_copy, then_named, given_reasons,
         when_checked, then_bad, given_files, when_read, then_gate)
