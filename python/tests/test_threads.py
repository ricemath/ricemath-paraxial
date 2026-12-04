#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check concurrent calls against serial results for every exported fixture call."""

import struct
from concurrent.futures import ThreadPoolExecutor
from dataclasses import astuple, is_dataclass
from time import monotonic

import ricemath_paraxial as rp
from test_replay import (
    FUNCTIONS,
    MISSING_C_EXPORTS,
    ReplayRow,
    call_arguments,
    replay_rows,
    require,
)

THREAD_LIMIT_SECONDS = 20


def outcome(row: ReplayRow) -> tuple[object, ...]:
    """Capture result bits or the error class, status and core field name."""
    function = FUNCTIONS[row.name][0][row.precision == "f32"]
    if not callable(function):
        raise TypeError(row.name)
    try:
        result = function(*call_arguments(row))
    except rp.ParaxialError as error:
        return type(error), error.status, error.name
    if is_dataclass(result) and not isinstance(result, type):
        result = astuple(result)
    values = result if isinstance(result, tuple) else (result,)
    return tuple(struct.pack(">d", value) for value in values)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every call runs four times, then match serial bits in 20 s."""
    started = monotonic()
    rows, _ = replay_rows()
    available = [row for row in rows if row.name not in MISSING_C_EXPORTS]
    covered = {row.name + ("_f32" if row.precision == "f32" else "") for row in available}
    require(covered == {name for name in rp.__all__ if name[0].islower()}, "missing calls")
    serial = [outcome(row) for row in available]
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the interpreter lock during each native call.
    with ThreadPoolExecutor(max_workers=8) as executor:
        concurrent = list(executor.map(outcome, available * 4))
    require(concurrent == serial * 4, "concurrent bits or error class/status/name differ")
    require(monotonic() - started < THREAD_LIMIT_SECONDS, "thread replay exceeded 20 seconds")
