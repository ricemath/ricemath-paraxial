# Copyright (c) 2026 Kevin J. Rice
"""Paraxial optics through the pyo3 module, or else the standard-library ctypes interface."""

from ._number_forms import install as _install
from ._library import LibraryNotFoundError as LibraryNotFoundError

try:
    from . import _native_pyo3 as _backend
except ImportError:
    _backend = None

if _backend is not None:
    __version__ = _backend.__version__
    _PUBLIC = {
        name: value
        for name, value in vars(_backend).items()
        if not name.startswith("_") and name not in {"pyrmathparaxial", "make_dataclass", "IntEnum"}
    }
else:
    from . import _errors
    from ._functions import FUNCTIONS
    from ._native import LIB, PUBLIC_TYPES

    __version__ = LIB.rm_paraxial_version().decode()
    _PUBLIC = PUBLIC_TYPES | FUNCTIONS | _errors.EXCEPTIONS

_PUBLIC = _install(_PUBLIC)

# The names are built at import time; __init__.pyi lists them for type checkers.
__all__ = list(_PUBLIC)  # pyright: ignore[reportUnsupportedDunderAll]
__all__ += ["LibraryNotFoundError"]  # pyright: ignore[reportUnsupportedDunderAll]
globals().update(_PUBLIC)
