# Copyright (c) 2026 Kevin J. Rice
"""The Ada coverage tool (tests/features/ada_uncertain_inventory.feature)."""

import pathlib
import subprocess
import sys

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
TOOL = ROOT / "tools" / "ada_uncertain_coverage.py"
bdd = pytest.importorskip("pytest_bdd")
given, then, when = bdd.given, bdd.then, bdd.when

bdd.scenarios("features/ada_uncertain_inventory.feature")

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
def given_header(sample, ctx):
    """Step reuse: none; this scenario builds its own header."""
    ctx["sample"] = sample


@when("tools/ada_uncertain_coverage.py reads it")
@when("the tool runs")
def when_reads(ctx):
    """Run the tool on the sample folders."""
    inc, ada = ctx["sample"]
    ctx["result"] = run("--include", str(inc), "--ada", str(ada))


@then("it lists each function one time and counts the _f32 form with its f64 form")
def then_lists_once(ctx):
    """Two functions, each reported once."""
    out = ctx["result"].stdout
    assert "C functions: 2;" in out
    assert out.count("missing: alpha") == out.count("missing: beta") == 1


@given("a sample Ada tree that does not have one of the listed functions")
def given_ada_tree(sample, ctx):
    """Ada tree with Alpha only."""
    _, ada = sample
    (ada / "p.ads").write_text(ADA)
    ctx["sample"] = sample


@then("it prints the name of that function and its exit code is not 0")
def then_missing(ctx):
    """Beta is missing, Alpha is not."""
    r = ctx["result"]
    assert r.returncode != 0
    assert "missing: beta" in r.stdout
    assert "missing: alpha" not in r.stdout


@given("the real capi/include/ and ada/")
def given_real(ctx):
    """The tool defaults point to the real folders."""
    ctx["sample"] = None


@when("the tool runs with --half first")
def when_half_first(ctx):
    """Run with the default folders."""
    ctx["result"] = run("--half", "first")


@then("its exit code is 0 and each function of the first half has an Ada form or a reason")
def then_first_half_ok(ctx):
    """Exit code 0."""
    r = ctx["result"]
    assert r.returncode == 0, r.stdout + r.stderr


# Steps are registered by their decorators; this tuple is the use of each name.
STEPS = (given_header, when_reads, then_lists_once, given_ada_tree, then_missing,
         given_real, when_half_first, then_first_half_ok)
