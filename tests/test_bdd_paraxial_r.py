# Copyright (c) 2026 Kevin J. Rice
"""R functions with uncertain inputs (tests/features/paraxial_r.feature).

Each scenario runs the test_that block of the same title in r/tests/testthat/test-uncertain.R
with offline S3 test doubles. The package is installed into a temporary folder first.
"""

import importlib
import os
import pathlib
import shutil
import subprocess
import tempfile
from typing import Any

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
pytest.importorskip("pytest_bdd")
RSCRIPT, R = shutil.which("Rscript"), shutil.which("R")
if not (ROOT / "target/release/libricemath_paraxial_capi.so").exists() or not (RSCRIPT and R):
    pytest.skip("the C library or R is not available", allow_module_level=True)

_bdd = importlib.import_module("pytest_bdd")
given, parsers, scenarios, then, when = (
    _bdd.given,
    _bdd.parsers,
    _bdd.scenarios,
    _bdd.then,
    _bdd.when,
)

scenarios("features/paraxial_r.feature")
Ctx = dict[str, Any]
RUNNER = """
library(testthat); library(ricemath.paraxial)
source("helper-shapes.R"); source("helper-uncertain.R")
res <- as.data.frame(test_file("test-uncertain.R", reporter = "silent"))
hit <- res[res$test == Sys.getenv("SCENARIO"), ]
cat(nrow(hit), sum(hit$failed), sum(hit$error), "\\n")
"""


@pytest.fixture(scope="session")
def library_folder() -> pathlib.Path:
    """Install the R package once into a temporary folder."""
    folder = pathlib.Path(tempfile.mkdtemp(prefix="rlib"))
    env = {
        **os.environ,
        "RICEMATH_CAPI_INCLUDE": str(ROOT / "capi/include"),
        "RICEMATH_CAPI_LIBDIR": str(ROOT / "target/release"),
    }
    subprocess.run(  # Install only this repository's R package into a temporary folder.
        [str(R), "CMD", "INSTALL", "--no-test-load", "-l", str(folder), str(ROOT / "r")],
        check=True,
        env=env,
        capture_output=True,
    )
    return folder


@pytest.fixture
def ctx() -> Ctx:
    """Share data between the steps of one scenario."""
    return {}


# New step: the installed package is the starting state of every R scenario.
@given("the R package built against the C library")
def _package(library_folder: pathlib.Path, ctx: Ctx) -> None:
    ctx["lib"] = library_folder


# New step: runs the test_that block named by the scenario.
@when(parsers.parse('the R scenario "{title}" runs'))
def _run(ctx: Ctx, title: str) -> None:
    env = {**os.environ, "R_LIBS": str(ctx["lib"]), "SCENARIO": title}
    done = subprocess.run(  # Run only the fixed runner text on this repository's R tests.
        [str(RSCRIPT), "-e", RUNNER],
        cwd=ROOT / "r/tests/testthat",
        env=env,
        capture_output=True,
        text=True,
        check=True,
    )
    ctx["counts"] = done.stdout.split()[-3:]


# New step: one block found, no failure, no error.
@then("the R scenario passes")
def _passes(ctx: Ctx) -> None:
    found, failed, errors = (int(n) for n in ctx["counts"])
    assert found >= 1
    assert failed == 0
    assert errors == 0
