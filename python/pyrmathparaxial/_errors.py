# Copyright (c) 2026 Kevin J. Rice
"""Typed exceptions preserve every C detail field for the current call."""

from enum import IntEnum

from ._native import LIB, Detail


class ErrorKind(IntEnum):
    """The kind of a native failure: the low byte of its status code."""

    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class ParaxialError(Exception):
    """A native failure with its code, argument position, and available numbers."""

    status: int
    kind: ErrorKind
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy caller-owned detail so later calls cannot change this error."""
        self.status, self.kind = status, ErrorKind(status & 255)
        self.kind_name = LIB.rm_paraxial_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        self.expected = detail.expected if detail.set & 1 else None
        self.found = detail.found if detail.set & 2 else None
        self.index = detail.index if detail.set & 4 else None
        self.expected_value = detail.expected_value if detail.set & 8 else None
        self.found_value = detail.found_value if detail.set & 16 else None
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class NearLimitWarning(UserWarning):
    """A measured input lies within two deviations of a limit or corner of its range."""


class InvalidInputError(ParaxialError, ValueError):
    """An input is outside its domain."""


class NoValueError(ParaxialError, ArithmeticError):
    """Valid inputs have no finite result."""


class NullPointerError(ParaxialError):
    """A required C pointer is null."""


class PanicError(ParaxialError):
    """The native library caught an internal panic."""


class UnknownError(ParaxialError):
    """The native library reported an unrecognized core failure."""


EXCEPTIONS = {
    cls.__name__: cls
    for cls in (
        ParaxialError,
        ErrorKind,
        NearLimitWarning,
        InvalidInputError,
        NoValueError,
        NullPointerError,
        PanicError,
        UnknownError,
    )
}


def check(code: int, detail: Detail) -> None:
    """Raise the exception corresponding to a nonzero C status."""
    if code:
        raise (InvalidInputError, NoValueError, NullPointerError, PanicError, UnknownError)[
            (code & 255) - 1
        ](code, detail)
