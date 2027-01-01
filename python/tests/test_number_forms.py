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
