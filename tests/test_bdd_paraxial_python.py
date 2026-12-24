# Copyright (c) 2026 Kevin J. Rice
"""Measured inputs through the Python functions (feature: tests/features/paraxial_python.feature).

The doubles below stand in for any uncertainty package; the tests are offline and fast.
"""

import inspect
import math
import pathlib
import sys
import warnings

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
pytest.importorskip("pytest_bdd")
if not (ROOT / "target/release/libricemath_paraxial_capi.so").exists():
    pytest.skip("the C library is not built", allow_module_level=True)

from pytest_bdd import given, scenarios, then, when  # noqa: E402

import pyrmathparaxial as pp  # noqa: E402
from pyrmathparaxial import _uncertain  # noqa: E402

scenarios("features/paraxial_python.feature")


class Measured:
    """A test double: a value with a deviation and its own covariance table."""

    def __init__(self, nominal, std_dev, terms=None):
        self.nominal, self.std_dev = nominal, std_dev
        self.terms = terms if terms is not None else {id(self): std_dev}
        self.base = nominal

    def derived(self, nominal, terms):
        out = Measured(nominal, math.sqrt(sum(t * t for t in terms.values())), terms)
        out.base = nominal
        return out

    def __sub__(self, other):
        if isinstance(other, Measured):
            return self + (-1.0 * other)
        return self.derived(self.nominal - other, dict(self.terms))

    def __rsub__(self, other):
        return self.derived(other - self.nominal, {k: -v for k, v in self.terms.items()})

    def __rmul__(self, g):
        return self.derived(g * self.nominal, {k: g * v for k, v in self.terms.items()})

    __mul__ = __rmul__

    def __add__(self, other):
        if isinstance(other, Measured):
            keys = set(self.terms) | set(other.terms)
            terms = {k: self.terms.get(k, 0.0) + other.terms.get(k, 0.0) for k in keys}
            return self.derived(self.nominal + other.nominal, terms)
        return self.derived(self.nominal + other, dict(self.terms))

    __radd__ = __add__

    def __neg__(self):
        return -1.0 * self


@pytest.fixture
def ctx():
    return {}


@given("the Python functions without measured inputs")
def _plain(ctx):
    ctx["f"] = pp.thin_lens


@when("every scoped function runs with plain numbers")
def _run_plain(ctx):
    ctx["plain"] = pp.thin_lens(0.1)
    ctx["sig"] = str(inspect.signature(pp.thin_lens))


@then("the result is the plain result and no measured lookup happens")
def _plain_ok(ctx):
    assert ctx["plain"] == pp.RayMatrix(1.0, 0.0, -10.0, 1.0)
    assert ctx["sig"] == "(focal_length: float) -> pyrmathparaxial._native.RayMatrix"
    assert "pyrmathuncertain" not in sys.modules
    with pytest.raises(pp.InvalidInputError):
        pp.thin_lens(0.0)
    with pytest.raises(TypeError):
        pp.thin_lens("x")


@given("a measured focal length")
def _measured(ctx):
    ctx["f"] = Measured(0.1, 1e-3)


@when("thin_lens runs with it")
def _run_measured(ctx):
    ctx["r"] = pp.thin_lens(ctx["f"])


@then("the nominal matches the plain call and the deviation follows the derivative")
def _measured_ok(ctx):
    r = ctx["r"]
    assert isinstance(r, pp.RayMatrix)
    assert r.c.nominal == pp.thin_lens(0.1).c
    assert r.c.std_dev == pytest.approx(1e-3 / 0.1**2, rel=1e-9)
    assert r.a.std_dev == 0.0
    mixed = pp.thin_lens_image(Measured(0.1, 1e-3), 0.3)
    assert mixed.distance.nominal == pp.thin_lens_image(0.1, 0.3).distance


@given("one measured input shared by two calls")
def _shared(ctx):
    ctx["f"] = Measured(0.1, 1e-3)


@when("the caller subtracts the two results")
def _subtract(ctx):
    seen = []
    real = _uncertain.correlation

    def spy(values, std):
        out = real(values, std)
        seen.append(out)
        return out

    _uncertain.correlation = spy
    try:
        a = pp.thin_lens(ctx["f"]).c
        b = pp.thin_lens(ctx["f"]).c
        x, y = Measured(0.1, 1e-3), Measured(0.1, 1e-3)
        ctx["pair"] = pp.thin_lens_image(x, y)
    finally:
        _uncertain.correlation = real
    ctx["diff"] = a - b
    ctx["seen"] = seen


@then("the deviation is zero and the correlation matrix reaches C")
def _shared_ok(ctx):
    assert ctx["diff"].std_dev == 0.0
    assert ctx["seen"]


@when("an input is correlated with another through covariance support")
def _correlated(ctx):
    class Linked(Measured):
        def correlation(self, other):
            return 1.0

    a, b = Linked(0.1, 1e-3), Linked(0.3, 1e-3)
    ctx["linked"] = _uncertain.correlation([a, b], [1e-3, 1e-3])


@then("C receives the stated correlation matrix")
def _corr_ok(ctx):
    assert ctx["linked"] == [1.0, 1.0, 1.0, 1.0]


@given("bad deviations and out-of-range nominals")
def _bad(ctx):
    ctx["bad"] = [-1.0, math.inf, math.nan]


@when("Python evaluates the inputs")
def _eval_bad(ctx):
    ctx["errors"] = []
    for d in ctx["bad"]:
        with pytest.raises(pp.InvalidInputError) as info:
            pp.thin_lens(Measured(0.1, d))
        ctx["errors"].append(str(info.value))
    with pytest.raises(pp.ParaxialError) as info:
        pp.thin_lens(Measured(0.0, 1e-3))
    ctx["range"] = str(info.value)


@then("the error names std_dev or the affected input")
def _bad_ok(ctx):
    assert all("std_dev" in e for e in ctx["errors"])
    assert "focal_length" in ctx["range"]


@given("a measured input within two deviations of its limit")
def _near(ctx):
    ctx["wavelength"] = Measured(1e-6, 0.6e-6)


@when("Python propagates the uncertainty")
def _propagate_near(ctx):
    with pytest.warns(pp.NearLimitWarning, match="wavelength"):
        ctx["r"] = pp.rayleigh_range(1e-3, ctx["wavelength"], 1.0)


@then("a NearLimitWarning names the input")
def _near_ok(ctx):
    assert issubclass(pp.NearLimitWarning, UserWarning)
    assert ctx["r"].nominal == pp.rayleigh_range(1e-3, 1e-6, 1.0)


@given("a measured geometry at the confocal seam")
def _seam(ctx):
    ctx["length"] = Measured(1.0, 1e-3)


@when("Python evaluates the result")
def _eval_seam(ctx):
    with pytest.raises(pp.NoValueError) as info:
        pp.cavity_waist(ctx["length"], 1.0, 1.0, 1e-6)
    ctx["error"] = str(info.value)
    ctx["partial"] = _uncertain.shape([pp.Image], [2], [None, Measured(1.0, 0.1)], {0: "unavailable: input"})


@then("losing every output raises a binding error and a lost field is None with a reason")
def _seam_ok(ctx):
    assert "unavailable" in ctx["error"]
    assert ctx["partial"].distance is None
    assert "unavailable" in ctx["partial"].unavailable["distance"]


@given("a batch array containing an uncertain number")
def _batch(ctx):
    ctx["batch"] = [pp.RayMatrix(Measured(1.0, 0.1), 0.0, 0.0, 1.0)]


@when("the Python batch function runs")
def _run_batch(ctx):
    with pytest.raises(TypeError) as info:
        pp.system_matrix(ctx["batch"])
    ctx["msg"] = str(info.value)


@then("it raises a clear type error")
def _batch_ok(ctx):
    assert "uncertain" in ctx["msg"]


@given("the Python type stub")
def _stub(ctx):
    ctx["stub"] = (ROOT / "python/pyrmathparaxial/__init__.pyi").read_text()


@when("its overloads are inspected")
def _inspect_stub(ctx):
    text = ctx["stub"]
    i = text.index("def thin_lens(")
    ctx["head"] = text[max(0, i - 40) : i]
    ctx["count"] = text.count("def thin_lens(")


@then("the plain signature comes first and the next overload accepts uncertain inputs")
def _stub_ok(ctx):
    text = ctx["stub"]
    first = text.index("def thin_lens(focal_length: float)")
    second = text.index("def thin_lens(focal_length: Scalar")
    assert first < second
    assert ctx["count"] == 2
