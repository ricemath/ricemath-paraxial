# Copyright (c) 2026 Kevin J. Rice
"""Given exact and single inputs, select the listed number form without rounding integers."""

from fractions import Fraction

import pyrmathparaxial as rp
import pytest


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
    import ast  # noqa: PLC0415 -- keep the example reader local to the coverage tests
    import operator  # noqa: PLC0415 -- only these arithmetic operations are accepted

    operations = {
        ast.Add: operator.add,
        ast.Sub: operator.sub,
        ast.Mult: operator.mul,
        ast.Div: operator.truediv,
        ast.Pow: operator.pow,
    }
    if isinstance(node, ast.Constant):
        return node.value
    if isinstance(node, ast.Tuple):
        return tuple(expression(n) for n in node.elts)
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        return -expression(node.operand)
    if isinstance(node, ast.BinOp):
        return operations[type(node.op)](expression(node.left), expression(node.right))
    if isinstance(node, ast.Name):
        return rp if node.id == "rp" else Fraction
    if isinstance(node, ast.Attribute):
        return getattr(expression(node.value), node.attr)
    if isinstance(node, ast.Call):
        return expression(node.func)(
            *(expression(n) for n in node.args),
            **{k.arg: expression(k.value) for k in node.keywords},
        )
    msg = "unsupported example expression"
    raise TypeError(msg)


def example_args(name: str) -> list:
    """Build arguments from the generated translation of the shared example."""
    import ast  # noqa: PLC0415 -- parsing is needed only by table replay

    from pyrmathparaxial._number_forms_generated import EXAMPLES, FORMS  # noqa: PLC0415

    tree = ast.parse("(" + EXAMPLES[name] + ",)", mode="eval")
    values = list(expression(tree.body))
    return [
        float(v) if kind == "f" else v for (_, kind), v in zip(FORMS[name][0], values, strict=True)
    ]


def test_table_coverage() -> None:
    """Given every shared form, when checking coverage, then bind it or state a page reason."""
    import csv  # noqa: PLC0415 -- the shared index is a coverage-test input
    from pathlib import Path  # noqa: PLC0415

    from pyrmathparaxial._number_forms_generated import EXAMPLES, FORMS  # noqa: PLC0415

    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    with (root / "docs/number-forms.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    assert set(FORMS) <= {r["function"] for r in rows}
    for row in rows:
        name = row["function"]
        if name not in FORMS:
            assert f"`{name}`:" in page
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
    import ast  # noqa: PLC0415 -- interpret only the expression in the shared formula column
    import csv  # noqa: PLC0415
    from pathlib import Path  # noqa: PLC0415

    from pyrmathparaxial import _functions  # noqa: PLC0415
    from pyrmathparaxial._number_forms_generated import EXAMPLES, FORMS  # noqa: PLC0415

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
                formula = __import__("re").sub(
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
            assert (
                float(integer_result) == rounded if ratio == "exact" else integer_result == rounded
            )


def test_numpy_dispatch() -> None:
    """Given optional numpy singles, when calling a base name, then use its native f32 form."""
    numpy = pytest.importorskip("numpy")
    from pyrmathparaxial._number_forms_generated import EXAMPLES, FORMS  # noqa: PLC0415

    for name in EXAMPLES:
        inputs, _, _, single = FORMS[name]
        if not single or not any(k == "f" for _, k in inputs):
            continue
        args = example_args(name)
        converted = [
            numpy.float32(v) if k == "f" else v for (_, k), v in zip(inputs, args, strict=True)
        ]
        assert getattr(rp, name)(*converted) == getattr(rp, name + "_f32")(*converted)
