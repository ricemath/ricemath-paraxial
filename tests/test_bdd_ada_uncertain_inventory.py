# Copyright (c) 2026 Kevin J. Rice
"""The Ada coverage tool (tests/features/ada_uncertain_inventory.feature)."""

import json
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


@pytest.fixture
def sample(tmp_path: pathlib.Path) -> tuple[pathlib.Path, pathlib.Path]:
    """Make a sample header folder and a sample Ada folder."""
    inc, ada = tmp_path / "include", tmp_path / "src"
    inc.mkdir()
    ada.mkdir()
    (inc / "x.h").write_text(HEADER)
    return inc, ada


@given("a sample C header with a _u form, a _propagate form and an _f32 form")
def given_header(sample: tuple[pathlib.Path, pathlib.Path], ctx: dict) -> None:
    """Step reuse: none; this scenario builds its own header."""
    ctx["sample"] = sample


@when("tools/ada_uncertain_coverage.py reads it")
@when("the tool runs")
def when_reads(ctx: dict) -> None:
    """Run the tool on the sample folders."""
    inc, ada = ctx["sample"]
    ctx["result"] = run("--include", str(inc), "--ada", str(ada))


@then("it lists each function one time and counts the _f32 form with its f64 form")
def then_lists_once(ctx: dict) -> None:
    """Two functions, each reported once."""
    out = ctx["result"].stdout
    assert "C functions: 2;" in out
    assert out.count("missing: alpha") == out.count("missing: beta") == 1


@given("a sample Ada tree that does not have one of the listed functions")
def given_ada_tree(sample: tuple[pathlib.Path, pathlib.Path], ctx: dict) -> None:
    """Ada tree with Alpha only."""
    _, ada = sample
    (ada / "p.ads").write_text(ADA)
    ctx["sample"] = sample


@then("it prints the name of that function and its exit code is not 0")
def then_missing(ctx: dict) -> None:
    """Beta is missing, Alpha is not."""
    r = ctx["result"]
    assert r.returncode != 0
    assert "missing: beta" in r.stdout
    assert "missing: alpha" not in r.stdout


@given("the real capi/include/ and ada/")
def given_real(ctx: dict) -> None:
    """Use the tool defaults, which point to the real folders."""
    ctx["sample"] = None


@when("the tool runs on the full list")
def when_full(ctx: dict) -> None:
    """Run with the default folders."""
    ctx["result"] = run()


@then("its exit code is 0 and each function has an Ada form or a reason")
def then_full_ok(ctx: dict) -> None:
    """Exit code 0, and the tool checked the full list."""
    r = ctx["result"]
    assert r.returncode == 0, r.stdout + r.stderr
    assert "checked: " + r.stdout.split("C functions: ")[1].split(";")[0] + ";" in r.stdout


# Steps are registered by their decorators; this tuple is the use of each name.
STEPS = (
    given_header,
    when_reads,
    then_lists_once,
    given_ada_tree,
    then_missing,
    given_real,
    when_full,
    then_full_ok,
)
