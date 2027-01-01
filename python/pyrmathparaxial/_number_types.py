# Copyright (c) 2026 Kevin J. Rice
"""Number annotations that do not import an optional numeric package."""

from fractions import Fraction
from typing import Protocol, TypeAlias


class Float32(Protocol):
    """The float conversion and dtype of a numpy single precision scalar."""

    @property
    def dtype(self) -> object:
        """Return the scalar's numeric dtype."""
        ...

    def __float__(self) -> float:
        """Convert the scalar to a Python float."""
        ...


Number: TypeAlias = float | int | Fraction | Float32
