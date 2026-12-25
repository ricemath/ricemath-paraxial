# Copyright (c) 2026 Kevin J. Rice
"""The Go coverage test (tests/features/go_uncertain_coverage.feature)."""

import contextlib
import importlib.util
import io
import pathlib
import shutil
import types

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
TOOL = ROOT / "tools" / "go_uncertain_coverage.py"
bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

bdd.scenarios("features/go_uncertain_coverage.feature")


class Result:
    """Exit code and output of one in-process tool run."""

    def __init__(self, returncode: int, stdout: str) -> None:
        """Store the exit code and output."""
        self.returncode = returncode
        self.stdout = stdout


def run(*args: str) -> Result:
    """Run the tool main function in this process and capture its output."""
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        code = load().main(list(args))
    return Result(code, buf.getvalue())


def load() -> types.ModuleType:
    """Import the tool module by path."""
    spec = importlib.util.spec_from_file_location("go_uncertain_coverage", TOOL)
    assert spec is not None
    assert spec.loader is not None
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


@pytest.fixture
def ctx() -> dict:
    """Return the shared state of one scenario."""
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
    """Check that the real tree passes."""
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
    """Check that the removed form is named."""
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
    """Check that both weak reasons are found and a real reason is not."""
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
    """Check that the gate calls the tool and the last gate line stays."""
    assert "tools/go_uncertain_coverage.py" in ctx["gate"]
    assert "GATE GREEN" in ctx["gate"].strip().splitlines()[-1]
    assert "Go uncertainty coverage" in ctx["log"]
