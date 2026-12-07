# Copyright (c) 2026 Kevin J. Rice
"""Paraxial optics through the standard-library ctypes interface."""

from . import _errors
from ._functions import FUNCTIONS
from ._native import LIB, PUBLIC_TYPES
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = LIB.rm_paraxial_version().decode()
# The names are built at import time; __init__.pyi lists them for type checkers.
__all__ = list(PUBLIC_TYPES) + list(FUNCTIONS) + ["LibraryNotFoundError"]  # pyright: ignore[reportUnsupportedDunderAll]
__all__ += list(_errors.EXCEPTIONS)  # pyright: ignore[reportUnsupportedDunderAll]
globals().update(PUBLIC_TYPES | FUNCTIONS | _errors.EXCEPTIONS)
