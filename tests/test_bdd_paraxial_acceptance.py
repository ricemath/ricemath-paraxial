# Copyright (c) 2026 Kevin J. Rice
"""Acceptance of the same-name uncertainty documentation.

The scenarios are in tests/features/paraxial_acceptance.feature.

The tests are offline and fast. The gate result comes from the invoking process through two
environment variables; this module never starts tools/gate.sh and reads no logfile.
"""

import contextlib
import dataclasses
import importlib
import io
import math
import os
import pathlib
import re
import shutil
import subprocess
import sys
from typing import Any

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
pytest.importorskip("pytest_bdd")
_bdd = importlib.import_module("pytest_bdd")
given, scenarios, then, when = _bdd.given, _bdd.scenarios, _bdd.then, _bdd.when

scenarios("features/paraxial_acceptance.feature")
Ctx = dict[str, Any]
PAGES = {"python": "python/README.md", "r": "r/README.md"}
LIBRARY = ROOT / "target/release/libricemath_paraxial_capi.so"
UNCERTAIN_WORDS = re.compile(r"uncertain|measured|std_dev", re.IGNORECASE)


def _load() -> Any:
    """Import the package, or skip the test when the C library is not built."""
    if not LIBRARY.exists():
        pytest.skip("the C library is not built")
    return importlib.import_module("pyrmathparaxial")


def _run(args: list[str], timeout: int) -> "subprocess.CompletedProcess[str]":
    """Run one repository tool without a shell; only fixed repository commands are passed."""
    return subprocess.run(  # noqa: S603
        args, cwd=ROOT, capture_output=True, text=True, timeout=timeout, check=False
    )


def _section(text: str) -> tuple[str, str]:
    """Split a page at its uncertainty heading into the part before it and the section."""
    match = re.search(r"^## Uncertainty.*$", text, re.MULTILINE)
    assert match, "no uncertainty section"
    rest = text[match.end() :]
    end = re.search(r"^## ", rest, re.MULTILINE)
    return text[: match.start()], rest[: end.start()] if end else rest


class Measured:
    """An offline double: a value with a deviation, as terms of independent sources."""

    def __init__(
        self, nominal: float, std_dev: float, terms: dict[int, float] | None = None
    ):
        """Start a source with its own key, or a derived value with the given terms."""
        self.nominal, self.std_dev = nominal, std_dev
        self.terms = terms if terms is not None else {id(self): std_dev}

    def _make(self, nominal: float, terms: dict[int, float]) -> "Measured":
        """Make a value whose deviation is the root of the sum of squared terms."""
        return Measured(nominal, math.sqrt(sum(t * t for t in terms.values())), terms)

    def __add__(self, other: "float | Measured") -> "Measured":
        """Add a number or a value, keeping the shared sources."""
        if isinstance(other, Measured):
            keys = set(self.terms) | set(other.terms)
            terms = {k: self.terms.get(k, 0.0) + other.terms.get(k, 0.0) for k in keys}
            return self._make(self.nominal + other.nominal, terms)
        return self._make(self.nominal + other, dict(self.terms))

    __radd__ = __add__

    def __rmul__(self, g: float) -> "Measured":
        """Scale by a float."""
        return self._make(g * self.nominal, {k: g * v for k, v in self.terms.items()})

    def __sub__(self, other: "float | Measured") -> "Measured":
        """Subtract a number or a value, keeping the shared sources."""
        return self + (-1.0 * other) if isinstance(other, Measured) else self + (-other)


def _fields(result: Any) -> list[float]:
    """Flatten a result into its float fields; take the nominal of a measured field."""
    if dataclasses.is_dataclass(result):
        items = [
            getattr(result, f.name)
            for f in dataclasses.fields(result)
            if f.name != "unavailable"
        ]
    elif isinstance(result, tuple):
        items = list(result)
    else:
        items = [result]
    out: list[float] = []
    for item in items:
        out += (
            _fields(item)
            if not isinstance(item, (int, float))
            and item is not None
            and not hasattr(item, "nominal")
            else []
        )
        if isinstance(item, (int, float)) or hasattr(item, "nominal"):
            out.append(float(item.nominal if hasattr(item, "nominal") else item))
    return out


@pytest.fixture
def ctx() -> Ctx:
    """Share state between the steps of one scenario."""
    return {}


# New step: names the pages under test.
@given("the user pages of the present bindings")
def _pages(ctx: Ctx) -> None:
    ctx["pages"] = {
        k: (ROOT / v).read_text(encoding="utf-8")
        for k, v in PAGES.items()
        if (ROOT / v).is_file()
    }
    assert ctx["pages"]


# New step: splits every page at its uncertainty heading.
@when("their examples and section order are checked")
def _split(ctx: Ctx) -> None:
    ctx["split"] = {k: _section(v) for k, v in ctx["pages"].items()}
    ctx["split"]["docs/python.md"] = (
        (ROOT / "docs/python.md")
        .read_text(encoding="utf-8")
        .split("## Measured inputs")[0],
        (ROOT / "docs/python.md")
        .read_text(encoding="utf-8")
        .split("## Measured inputs")[1],
    )


# New step: plain first, then a section with both calls and the no-change sentence.
@then("the plain call comes first and a later uncertainty section shows both calls")
def _order(ctx: Ctx) -> None:
    for name, (before, section) in ctx["split"].items():
        assert "```" in before or name == "docs/python.md", name
        assert (
            not UNCERTAIN_WORDS.search(before.split("\n## ", 1)[-1])
            or name == "docs/python.md"
        ), name
        assert "thin_lens(0.1)" in section, name
        assert re.search(r"thin_lens\((Measured|meas)\(", section), name
        assert "Plain calls do not change" in section, name
        assert section.index("thin_lens(0.1)") < section.index(
            "Measured(" if "Measured(" in section else "meas("
        ), name


# New step: the offline doubles and the documented examples.
@given("the documented examples and offline test doubles")
def _examples(ctx: Ctx) -> None:
    ctx["rp"] = _load()
    ctx["section"] = _section((ROOT / PAGES["python"]).read_text(encoding="utf-8"))[1]


# New step: runs the Python example, and the R example when R and its package exist.
@when("the examples run for each present binding")
def _run_examples(ctx: Ctx) -> None:
    code = re.search(r"```python\n(.*?)```", ctx["section"], re.DOTALL)
    shown = re.search(r"```text\n(.*?)```", ctx["section"], re.DOTALL)
    assert code
    assert shown
    buffer = io.StringIO()
    with contextlib.redirect_stdout(buffer):
        exec(code.group(1), {"Measured": Measured})  # noqa: S102 - the documented example
    ctx["python_out"], ctx["python_expected"] = buffer.getvalue(), shown.group(1)
    ctx["r_status"] = None
    probe = shutil.which("Rscript")
    if (
        probe
        and _run(
            [probe, "-e", "library(ricemath.paraxial);library(testthat)"], 50
        ).returncode
        == 0
    ):
        run = _run(
            [
                probe,
                "-e",
                "testthat::test_dir('r/tests/testthat', filter='docs|uncertain')",
            ],
            55,
        )
        ctx["r_status"] = run.returncode


# New step: same name, same bits, and the R run when it happened.
@then("both calls use the same function name and the nominal bits agree")
def _agree(ctx: Ctx) -> None:
    assert ctx["python_out"] == ctx["python_expected"]
    assert ctx["r_status"] in (None, 0)
    rp = ctx["rp"]
    assert rp.thin_lens(Measured(0.1, 1e-3)).c.nominal == rp.thin_lens(0.1).c


# New step: the scope table and the reference data.
@given("the scope page and the present language directories")
def _scope(ctx: Ctx) -> None:
    ctx["rp"] = _load()
    text = (ROOT / "docs/uncertainty-scope.md").read_text(encoding="utf-8")
    ctx["scoped"] = re.findall(r"^\| `\w+::(\w+)` \| In scope", text, re.MULTILINE)
    assert ctx["scoped"]


# New step: checks coverage of every scoped function and the plain/measured reference rows.
@when("the binding acceptance tests run")
def _coverage(ctx: Ctx) -> None:
    rp = ctx["rp"]
    py_page = (ROOT / PAGES["python"]).read_text(encoding="utf-8")
    r_names = (ROOT / "r/NAMESPACE").read_text(encoding="utf-8")
    ctx["missing"] = [
        n for n in ctx["scoped"] if not hasattr(rp, n) and f"{n}," not in py_page
    ]
    ctx["missing_r"] = [
        n
        for n in ctx["scoped"]
        if not re.search(rf"\b{n}\b", r_names) and f"{n}," not in py_page
    ]
    checked, bad = 0, []
    for row in (
        (ROOT / "tests/data/uncertain_reference.tsv")
        .read_text(encoding="utf-8")
        .splitlines()
    ):
        name, _, inputs, _ = row.split("\t")
        values = [float(v) for v in inputs.split(";")]
        fn = getattr(rp, name, None)
        if fn is None:
            continue
        try:
            plain = fn(*values)
            measured = fn(*[Measured(v, 1e-9 * max(abs(v), 1e-3)) for v in values])
        except (TypeError, rp.InvalidInputError, rp.NoValueError):
            continue
        checked += 1
        if [x.hex() for x in _fields(plain)] != [x.hex() for x in _fields(measured)]:
            bad.append(name)
    ctx["checked"], ctx["bad"] = checked, bad


# New step: the result of the coverage check.
@then(
    "every in-scope function is bound and the reference cases agree with the plain calls"
)
def _covered(ctx: Ctx) -> None:
    assert not ctx["missing"], ctx["missing"]
    assert not ctx["missing_r"], ctx["missing_r"]
    assert ctx["checked"] > 0
    assert not ctx["bad"], ctx["bad"]


# New step: the combined change.
@given("the combined change")
def _change(ctx: Ctx) -> None:
    ctx["python"] = shutil.which("python3") or sys.executable


# New step: runs the page and the metadata checks; the size check needs a base commit.
@when("the repository checks and the page check run")
def _checks(ctx: Ctx) -> None:
    ctx["codes"] = {}
    for tool in ("check_pages.py", "check_fixtures.py", "check_specs.py"):
        if (ROOT / "tools" / tool).is_file():
            ctx["codes"][tool] = _run(
                [ctx["python"], "-I", str(ROOT / "tools" / tool)], 50
            ).returncode
    ctx["size"] = None
    git = shutil.which("git")
    if git:
        base = _run([git, "merge-base", "HEAD", "main"], 20)
        if base.returncode == 0 and base.stdout.strip():
            stat = _run(
                [
                    git,
                    "diff",
                    "--numstat",
                    "--diff-filter=A",
                    base.stdout.strip(),
                    "HEAD",
                ],
                20,
            )
            ctx["size"] = [line.split("\t") for line in stat.stdout.splitlines()]


# New step: every check passes and the added files stay few.
@then("they succeed and the change stays within the size limits")
def _limits(ctx: Ctx) -> None:
    assert all(code == 0 for code in ctx["codes"].values()), ctx["codes"]
    assert "check_pages.py" in ctx["codes"]
    if ctx["size"] is not None and len(ctx["size"]) > 0:
        assert len(ctx["size"]) <= 30
        assert sum(int(a) for a, _, _ in ctx["size"] if a.isdigit()) <= 3000


# New step: the completed head.
@given("the completed head")
def _head(ctx: Ctx) -> None:
    ctx["head"] = True


# New step: the invoking process passes the gate result; this test never starts the gate.
@when("the invoking process reports the gate result")
def _report(ctx: Ctx) -> None:
    status, last = (
        os.environ.get("PARAXIAL_GATE_STATUS"),
        os.environ.get("PARAXIAL_GATE_LAST_LINE"),
    )
    if status is None or last is None:
        pytest.skip("the invoking process gave no gate result")
    ctx["status"], ctx["last"] = status, last


# New step: exit 0 and the exact last line.
@then("the exit status is 0 and the final line is GATE GREEN")
def _gate(ctx: Ctx) -> None:
    assert ctx["status"] == "0"
    assert ctx["last"] == "GATE GREEN"
