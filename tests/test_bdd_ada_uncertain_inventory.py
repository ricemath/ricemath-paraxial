# Copyright (c) 2026 Kevin J. Rice
"""The Ada coverage tool (tests/features/ada_uncertain_inventory.feature)."""

import pathlib
import subprocess
import sys
import tempfile

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
TOOL = ROOT / "tools" / "ada_uncertain_coverage.py"
pytest.importorskip("pytest_bdd")
from pytest_bdd import given, parsers, scenarios, then, when  # noqa: E402

scenarios("features/ada_uncertain_inventory.feature")

HEADER = """
int32_t rm_paraxial_alpha_u(rm_measured a, rm_paraxial_measured_out *out);
int32_t rm_paraxial_alpha_propagate(const double *values, double *out);
int32_t rm_paraxial_alpha_f32_u(rm_measured a, rm_paraxial_measured_out *out);
int32_t rm_paraxial_beta_propagate(const double *values, double *out);
"""
ADA = """
package P is
   function Alpha (X : U.Measured; Corr : U.Correlation) return U.Output;
end P;
"""


def run(*args: str) -> subprocess.CompletedProcess[str]:
    """Run the tool; the caller owns the arguments."""
    return subprocess.run(
        [sys.executable, "-I", str(TOOL), *args], capture_output=True, text=True, check=False
    )


@pytest.fixture
def ctx() -> dict:
    """Shared state of one scenario."""
    return {}


@pytest.fixture
def sample(tmp_path: pathlib.Path) -> tuple[pathlib.Path, pathlib.Path]:
    """A sample header folder and a sample Ada folder."""
    inc, ada = tmp_path / "include", tmp_path / "src"
    inc.mkdir()
    ada.mkdir()
    (inc / "x.h").write_text(HEADER)
    return inc, ada


@given("a sample C header with a _u form, a _propagate form and an _f32 form")
def _(sample, ctx):  # noqa: ANN001
    ctx["sample"] = sample


@when("tools/ada_uncertain_coverage.py reads it")
def _(ctx):  # noqa: ANN001
    inc, ada = ctx["sample"]
    ctx["result"] = run("--include", str(inc), "--ada", str(ada))


@then("it lists each function one time and counts the _f32 form with its f64 form")
def _(ctx):  # noqa: ANN001
    out = ctx["result"].stdout
    assert "C functions: 2;" in out
    assert out.count("missing: alpha") == 1 and out.count("missing: beta") == 1


@given("a sample Ada tree that does not have one of the listed functions")
def _(sample, ctx):  # noqa: ANN001
    inc, ada = sample
    (ada / "p.ads").write_text(ADA)
    ctx["sample"] = sample


@when("the tool runs")
def _(ctx):  # noqa: ANN001
    inc, ada = ctx["sample"]
    ctx["result"] = run("--include", str(inc), "--ada", str(ada))


@then("it prints the name of that function and its exit code is not 0")
def _(ctx):  # noqa: ANN001
    r = ctx["result"]
    assert r.returncode != 0
    assert "missing: beta" in r.stdout and "missing: alpha" not in r.stdout


@given("the real capi/include/ and ada/")
def _(ctx):  # noqa: ANN001
    ctx["sample"] = None


@when("the tool runs with --half first")
def _(ctx):  # noqa: ANN001
    ctx["result"] = run("--half", "first")


@then("its exit code is 0 and each function of the first half has an Ada form or a reason")
def _(ctx):  # noqa: ANN001
    r = ctx["result"]
    assert r.returncode == 0, r.stdout + r.stderr
