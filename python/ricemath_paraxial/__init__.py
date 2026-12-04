"""Paraxial optics through the standard-library ctypes interface."""

from ._errors import (
    ErrorKind as ErrorKind,
    ParaxialError as ParaxialError,
    InvalidInputError as InvalidInputError,
    NoValueError as NoValueError,
    NullPointerError as NullPointerError,
    PanicError as PanicError,
    UnknownError as UnknownError,
)
from ._functions import FUNCTIONS
from ._native import LIB, PUBLIC_TYPES
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = LIB.rm_paraxial_version().decode()
globals().update(PUBLIC_TYPES)
globals().update(FUNCTIONS)
__all__ = [*PUBLIC_TYPES, *FUNCTIONS, "LibraryNotFoundError", "ErrorKind", "ParaxialError", "InvalidInputError", "NoValueError", "NullPointerError", "PanicError", "UnknownError"]
