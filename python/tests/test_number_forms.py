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
    with pytest.raises(ValueError, match="f32"):
        rp.propagation_f32(1e39)


def test_large_exact_integer() -> None:
    """Given an integer above binary64 precision, when exact form exists, then preserve it."""
    assert rp.g_parameter(2**53 + 1, 1) == Fraction(-(2**53))
