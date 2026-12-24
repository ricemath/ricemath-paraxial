# Copyright (c) 2026 Kevin J. Rice
"""Measured inputs through the Python functions (tests/features/paraxial_python.feature).

The doubles below stand in for any uncertainty package; the tests are offline and fast.
"""

import importlib
import inspect
import math
import pathlib
import sys
from typing import Any

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
pytest.importorskip("pytest_bdd")
if not (ROOT / "target/release/libricemath_paraxial_capi.so").exists():
    pytest.skip("the C library is not built", allow_module_level=True)

pp = importlib.import_module("pyrmathparaxial")
_uncertain = importlib.import_module("pyrmathparaxial._uncertain")
_bdd = importlib.import_module("pytest_bdd")
given, scenarios, then, when = _bdd.given, _bdd.scenarios, _bdd.then, _bdd.when

scenarios("features/paraxial_python.feature")
Ctx = dict[str, Any]


class Measured:
    """A test double: a value with a deviation, kept as terms of independent sources."""

    def __init__(self, nominal: float, std_dev: float, terms: dict[int, float] | None = None) -> None:
        """Start a source with its own key, or a derived value with the given terms."""
        self.nominal, self.std_dev = nominal, std_dev
        self.terms = terms if terms is not None else {id(self): std_dev}

    def derived(self, nominal: float, terms: dict[int, float]) -> "Measured":
        """Make a value whose deviation is the root of the sum of squared terms."""
        return Measured(nominal, math.sqrt(sum(t * t for t in terms.values())), terms)

    def __sub__(self, other: "float | Measured") -> "Measured":
        """Subtract a number or another value, keeping the shared sources."""
        if isinstance(other, Measured):
            return self + (-1.0 * other)
        return self.derived(self.nominal - other, dict(self.terms))

    def __rmul__(self, g: float) -> "Measured":
        """Scale by a float."""
        return self.derived(g * self.nominal, {k: g * v for k, v in self.terms.items()})

    def __add__(self, other: "float | Measured") -> "Measured":
        """Add a number or another value, keeping the shared sources."""
        if isinstance(other, Measured):
            keys = set(self.terms) | set(other.terms)
            terms = {k: self.terms.get(k, 0.0) + other.terms.get(k, 0.0) for k in keys}
            return self.derived(self.nominal + other.nominal, terms)
        return self.derived(self.nominal + other, dict(self.terms))

    __radd__ = __add__


class Linked(Measured):
    """A double that states a full correlation with every other value."""

    def correlation(self, other: Measured) -> float:  # noqa: ARG002 - the double ignores it.
        """Return the stated correlation."""
        return 1.0


@pytest.fixture
def ctx() -> Ctx:
    """Share data between the steps of one scenario."""
    return {}


# New step: the first plain-compatibility step names the starting state.
@given("the Python functions without measured inputs")
def _plain() -> None:
    assert pp.thin_lens


# New step: runs the plain path for one function and records its signature.
@when("every scoped function runs with plain numbers")
def _run_plain(ctx: Ctx) -> None:
    ctx["plain"] = pp.thin_lens(0.1)
    ctx["sig"] = str(inspect.signature(pp.thin_lens))


# New step: checks bits, signature, errors and the absence of an uncertainty import.
@then("the result is the plain result and no measured lookup happens")
def _plain_ok(ctx: Ctx) -> None:
    assert ctx["plain"] == pp.RayMatrix(1.0, 0.0, -10.0, 1.0)
    assert ctx["sig"].startswith("(focal_length: float)")
    assert "pyrmathuncertain" not in sys.modules
    with pytest.raises(pp.InvalidInputError):
        pp.thin_lens(0.0)
    with pytest.raises(TypeError):
        pp.thin_lens("x")  # pyright: ignore[reportArgumentType]


# New step: a measured focal length.
@given("a measured focal length")
def _measured(ctx: Ctx) -> None:
    ctx["f"] = Measured(0.1, 1e-3)


# New step: the measured call.
@when("thin_lens runs with it")
def _run_measured(ctx: Ctx) -> None:
    ctx["r"] = pp.thin_lens(ctx["f"])  # pyright: ignore[reportArgumentType]


# New step: nominal bits and deviation against the closed form 1/f^2.
@then("the nominal matches the plain call and the deviation follows the derivative")
def _measured_ok(ctx: Ctx) -> None:
    r = ctx["r"]
    assert r.c.nominal == pp.thin_lens(0.1).c  # pyright: ignore[reportAttributeAccessIssue]
    assert r.c.std_dev == pytest.approx(1e-3 / 0.1**2, rel=1e-9)  # pyright: ignore[reportAttributeAccessIssue]
    assert r.a.std_dev == 0.0  # pyright: ignore[reportAttributeAccessIssue]
    mixed = pp.thin_lens_image(Measured(0.1, 1e-3), 0.3)  # pyright: ignore[reportArgumentType]
    assert mixed.distance.nominal == pp.thin_lens_image(0.1, 0.3).distance  # pyright: ignore[reportAttributeAccessIssue]


# New step: one source used by two calls.
@given("one measured input shared by two calls")
def _shared(ctx: Ctx) -> None:
    ctx["f"] = Measured(0.1, 1e-3)


# New step: subtracts the two results and records the matrix that reached C.
@when("the caller subtracts the two results")
def _subtract(ctx: Ctx, monkeypatch: pytest.MonkeyPatch) -> None:
    seen: list[object] = []
    real = _uncertain.correlation

    def spy(values: list[object], std: list[float]) -> list[float] | None:
        """Record the matrix that goes to C."""
        out = real(values, std)
        seen.append(out)
        return out

    monkeypatch.setattr(_uncertain, "correlation", spy)
    a = pp.thin_lens(ctx["f"]).c  # pyright: ignore[reportArgumentType]
    b = pp.thin_lens(ctx["f"]).c  # pyright: ignore[reportArgumentType]
    ctx["diff"] = a - b
    ctx["seen"] = seen


# New step: the shared source cancels exactly.
@then("the deviation is zero and the correlation matrix reaches C")
def _shared_ok(ctx: Ctx) -> None:
    assert ctx["diff"].std_dev == 0.0  # pyright: ignore[reportAttributeAccessIssue]
    assert ctx["seen"]


# New step: two linked inputs.
@when("an input is correlated with another through covariance support")
def _correlated(ctx: Ctx) -> None:
    a, b = Linked(0.1, 1e-3), Linked(0.3, 1e-3)
    ctx["linked"] = _uncertain.correlation([a, b], [1e-3, 1e-3])
    pair = pp.thin_lens_image(a, b)  # pyright: ignore[reportArgumentType]
    ctx["pair"] = pair


# New step: the stated matrix.
@then("C receives the stated correlation matrix")
def _corr_ok(ctx: Ctx) -> None:
    assert ctx["linked"] == [1.0, 1.0, 1.0, 1.0]


# New step: bad deviations and a nominal outside its range.
@given("bad deviations and out-of-range nominals")
def _bad(ctx: Ctx) -> None:
    ctx["bad"] = [-1.0, math.inf, math.nan]


# New step: runs each bad input and keeps the messages.
@when("Python evaluates the inputs")
def _eval_bad(ctx: Ctx) -> None:
    ctx["errors"] = []
    for d in ctx["bad"]:  # pyright: ignore[reportGeneralTypeIssues]
        with pytest.raises(pp.InvalidInputError) as info:
            pp.thin_lens(Measured(0.1, d))  # pyright: ignore[reportArgumentType]
        ctx["errors"].append(str(info.value))  # pyright: ignore[reportAttributeAccessIssue]
    with pytest.raises(pp.ParaxialError) as info:
        pp.thin_lens(Measured(0.0, 1e-3))  # pyright: ignore[reportArgumentType]
    ctx["range"] = str(info.value)


# New step: the messages name std_dev or the input.
@then("the error names std_dev or the affected input")
def _bad_ok(ctx: Ctx) -> None:
    assert all("std_dev" in e for e in ctx["errors"])  # pyright: ignore[reportGeneralTypeIssues]
    assert "focal_length" in ctx["range"]  # pyright: ignore[reportOperatorIssue]


# New step: a wavelength with a large deviation.
@given("a measured input within two deviations of its limit")
def _near(ctx: Ctx) -> None:
    ctx["wavelength"] = Measured(1e-6, 0.6e-6)


# New step: propagation with the warning expected.
@when("Python propagates the uncertainty")
def _propagate_near(ctx: Ctx) -> None:
    with pytest.warns(pp.NearLimitWarning, match="wavelength"):
        ctx["r"] = pp.rayleigh_range(1e-3, ctx["wavelength"], 1.0)  # pyright: ignore[reportArgumentType]


# New step: the warning class and the nominal bits.
@then("a NearLimitWarning names the input")
def _near_ok(ctx: Ctx) -> None:
    assert issubclass(pp.NearLimitWarning, UserWarning)
    assert ctx["r"].nominal == pp.rayleigh_range(1e-3, 1e-6, 1.0)  # pyright: ignore[reportAttributeAccessIssue]


# New step: the confocal geometry with an uncertain length.
@given("a measured geometry at the confocal seam")
def _seam(ctx: Ctx) -> None:
    ctx["length"] = Measured(1.0, 1e-3)


# New step: a total loss raises; a partial loss is built with the result helper.
@when("Python evaluates the result")
def _eval_seam(ctx: Ctx) -> None:
    with pytest.raises(pp.NoValueError) as info:
        pp.cavity_waist(ctx["length"], 1.0, 1.0, 1e-6)  # pyright: ignore[reportArgumentType]
    ctx["error"] = str(info.value)
    cells = [None, Measured(1.0, 0.1)]
    ctx["partial"] = _uncertain.shape([pp.Image], [2], cells, {0: "unavailable: input"})


# New step: the error and the None field with its reason.
@then("losing every output raises a binding error and a lost field is None with a reason")
def _seam_ok(ctx: Ctx) -> None:
    assert "unavailable" in ctx["error"]  # pyright: ignore[reportOperatorIssue]
    assert ctx["partial"].distance is None  # pyright: ignore[reportAttributeAccessIssue]
    assert "unavailable" in ctx["partial"].unavailable["distance"]  # pyright: ignore[reportAttributeAccessIssue]


# New step: a matrix batch with a measured element.
@given("a batch array containing an uncertain number")
def _batch(ctx: Ctx) -> None:
    ctx["batch"] = [pp.RayMatrix(Measured(1.0, 0.1), 0.0, 0.0, 1.0)]  # pyright: ignore[reportArgumentType]


# New step: the batch call.
@when("the Python batch function runs")
def _run_batch(ctx: Ctx) -> None:
    with pytest.raises(TypeError) as info:
        pp.system_matrix(ctx["batch"])  # pyright: ignore[reportArgumentType]
    ctx["msg"] = str(info.value)


# New step: the message.
@then("it raises a clear type error")
def _batch_ok(ctx: Ctx) -> None:
    assert "uncertain" in ctx["msg"]  # pyright: ignore[reportOperatorIssue]


# New step: reads the stub text.
@given("the Python type stub")
def _stub(ctx: Ctx) -> None:
    ctx["stub"] = (ROOT / "python/pyrmathparaxial/__init__.pyi").read_text()


# New step: counts the overloads of one function.
@when("its overloads are inspected")
def _inspect_stub(ctx: Ctx) -> None:
    ctx["count"] = ctx["stub"].count("def thin_lens(")  # pyright: ignore[reportAttributeAccessIssue]


# New step: plain first, measured second.
@then("the plain signature comes first and the next overload accepts uncertain inputs")
def _stub_ok(ctx: Ctx) -> None:
    text = str(ctx["stub"])
    assert text.index("def thin_lens(focal_length: float)") < text.index(
        "def thin_lens(focal_length: Scalar)",
    )
    assert ctx["count"] == 2
