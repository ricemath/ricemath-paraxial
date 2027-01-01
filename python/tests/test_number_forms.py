# Copyright (c) 2026 Kevin J. Rice
"""Given exact and single inputs, select the listed number form without rounding integers."""

import ast
import csv
import operator
import re
import subprocess
from fractions import Fraction
from pathlib import Path

import pyrmathparaxial as rp
import pytest
from pyrmathparaxial import _functions
from pyrmathparaxial._number_forms_generated import EXAMPLES, FORMS


def test_exact_dispatch() -> None:
    """Given integers or fractions, when exact arithmetic exists, then return a Fraction."""
    assert isinstance(rp.g_parameter(1, Fraction(1, 2)), Fraction)
    assert rp.g_parameter(1, Fraction(1, 2)) == Fraction(1, 2)


def test_large_rounded_integer() -> None:
    """Given an unrepresentable integer, when rounding is required, then refuse it."""
    with pytest.raises(ValueError, match="exact"):
        rp.propagation(2**53 + 1)


def test_bool_refused() -> None:
    """Given a bool real argument, when called, then refuse it."""
    with pytest.raises(TypeError):
        rp.propagation(distance=True)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_mixed_large_integer(suffix: str) -> None:
    """Given a float beside an unrepresentable int, when called, then refuse conversion."""
    with pytest.raises(ValueError, match="exact"):
        getattr(rp, "g_parameter" + suffix)(2**53 + 1, 0.5)


def test_zero_denominator() -> None:
    """Given a denominator of zero, when constructing a call input, then fail before native code."""
    with pytest.raises(ZeroDivisionError):
        rp.g_parameter(Fraction(1, 0), 1)


def test_f32_overflow() -> None:
    """Given a finite value above the single range, when calling f32, then refuse it."""
    with pytest.raises(rp.InvalidInputError):
        rp.propagation_f32(1e39)


def test_large_exact_integer() -> None:
    """Given an integer above binary64 precision, when exact form exists, then preserve it."""
    assert rp.g_parameter(2**53 + 1, 1) == Fraction(-(2**53))


def expression(node: object) -> object:
    """Read only numeric expressions and the constructors used by shared examples."""
    operations = {
        ast.Add: operator.add,
        ast.Sub: operator.sub,
        ast.Mult: operator.mul,
        ast.Div: operator.truediv,
        ast.Pow: operator.pow,
    }
    if isinstance(node, ast.Constant):
        return node.value
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        operand = expression(node.operand)
        assert isinstance(operand, (int, float, Fraction))
        return -operand
    if isinstance(node, ast.BinOp):
        return operations[type(node.op)](expression(node.left), expression(node.right))
    if isinstance(node, ast.Name):
        return rp if node.id == "rp" else Fraction
    if isinstance(node, ast.Attribute):
        return getattr(expression(node.value), node.attr)
    if isinstance(node, ast.Call):
        function = expression(node.func)
        assert callable(function)
        return function(
            *(expression(n) for n in node.args),
            **{k.arg: expression(k.value) for k in node.keywords if k.arg is not None},
        )
    msg = "unsupported example expression"
    raise TypeError(msg)


def example_args(name: str) -> list:
    """Build arguments from the generated translation of the shared example."""
    tree = ast.parse("(" + EXAMPLES[name] + ",)", mode="eval")
    assert isinstance(tree.body, ast.Tuple)
    values = [expression(n) for n in tree.body.elts]
    arguments = []
    for (_, kind), value in zip(FORMS[name][0], values, strict=True):
        if kind == "f":
            assert isinstance(value, (int, float, Fraction))
            arguments.append(float(value))
        else:
            arguments.append(value)
    return arguments


def test_table_coverage() -> None:
    """Given every shared form, when checking coverage, then bind it or state a page reason."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    with (root / "docs/number-forms.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    assert set(FORMS) <= {r["function"] for r in rows}
    for row in rows:
        name = row["function"]
        if name not in FORMS:
            assert f"`{name}`: no plain binding" in page
            continue
        inputs, _, ratio, single = FORMS[name]
        assert hasattr(rp, name)
        assert single == (row["f32"] != "-")
        if single:
            assert hasattr(rp, name + "_f32")
        if row["ratio"] != "-":
            assert ratio == row["ratio"]
            assert name in EXAMPLES
        else:
            assert ratio == "-"
            assert f"`{name}`:" in page
        assert all(kind != "size" for _, kind in inputs) or ratio == "-"


def test_all_table_examples() -> None:
    """Given each listed example, when calling every form, then match native or exact output."""
    root = Path(__file__).resolve().parents[2]
    with (root / "docs/number-forms.tsv").open() as stream:
        rows = {r["function"]: r for r in csv.DictReader(stream, delimiter="\t")}
    for name in EXAMPLES:
        inputs, _, ratio, single = FORMS[name]
        args = example_args(name)
        function = getattr(rp, name)
        if single:
            assert getattr(rp, name + "_f32")(*args) == _functions.FUNCTIONS[name + "_f32"](*args)
        if ratio == "-":
            continue
        exact = [
            Fraction(str(v)) if kind == "f" else v
            for (_, kind), v in zip(inputs, args, strict=True)
        ]
        actual = function(*exact)
        if ratio == "exact":
            formula = rows[name]["formula"]
            for (parameter, _), value in zip(inputs, exact, strict=True):
                formula = re.sub(
                    rf"\b{parameter}\b",
                    f"Fraction({value.numerator}, {value.denominator})",
                    formula,
                )
            assert isinstance(actual, Fraction)
            assert actual == expression(ast.parse(formula, mode="eval").body)
        else:
            assert actual == _functions.FUNCTIONS[name](*args)
        integers = [v.numerator if isinstance(v, Fraction) else v for v in exact]
        as_floats = [
            float(v) if kind == "f" else v for (_, kind), v in zip(inputs, integers, strict=True)
        ]
        try:
            rounded = _functions.FUNCTIONS[name](*as_floats)
        except rp.ParaxialError as error:
            with pytest.raises(type(error)):
                function(*integers)
        else:
            integer_result = function(*integers)
            if ratio == "exact":
                assert isinstance(integer_result, Fraction)
                assert float(integer_result) == pytest.approx(rounded, rel=1e-14), name
            else:
                assert integer_result == rounded, name


def test_numpy_dispatch() -> None:
    """Given optional numpy singles, when calling a base name, then use its native f32 form."""
    numpy = pytest.importorskip("numpy")

    for name in EXAMPLES:
        inputs, _, _, single = FORMS[name]
        if not single or not any(k == "f" for _, k in inputs):
            continue
        args = example_args(name)
        converted = [
            numpy.float32(v) if k == "f" else v for (_, k), v in zip(inputs, args, strict=True)
        ]
        assert getattr(rp, name)(*converted) == getattr(rp, name + "_f32")(*converted)


def test_numpy_is_not_imported() -> None:
    """Given a fresh interpreter, when calling the package, then leave numpy absent."""
    result = subprocess.run(
        [
            "/usr/bin/env",
            "python3",
            "-c",
            (
                "import sys; import pyrmathparaxial as rp; "
                "rp.g_parameter(1, 2); assert 'numpy' not in sys.modules"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
    )
    assert result.returncode == 0, result.stderr


def test_fraction_integer_precision() -> None:
    """Given a ratio with an unrepresentable integer numerator, when rounded, then refuse it."""
    with pytest.raises((ValueError, rp.InvalidInputError)):
        rp.propagation(Fraction(2**53 + 1, 1))
