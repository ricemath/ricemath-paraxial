#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given lens, matrix and Seidel calls, preserve core bits and native error details."""

import inspect
import math
import struct
from collections import Counter
from itertools import chain

import pytest
import ricemath_paraxial as rp
from ricemath_paraxial import _functions, _native
from test_part1 import CORE_NAMES, cases, compare_native_error, require
from test_part1 import test_core_bits as check_core_bits

MODULES = {
    "lens": (
        "thick_lens_matrix",
        "thick_lens_focal_length",
        "thin_lens_image",
        "abbe_number",
        "partial_dispersion",
        "axial_colour",
        "achromat_powers",
        "secondary_spectrum",
    ),
    "matrix": (
        "propagation",
        "thin_lens",
        "curved_mirror",
        "curved_interface",
        "compose",
        "grin_medium",
        "matrix_power",
        "system_matrix",
        "trace_ray",
        "real_refract",
        "real_transfer",
        "determinant",
    ),
    "seidel": (
        "surface_seidel",
        "system_seidel",
        "stop_shift_seidel",
        "thin_lens_seidel",
        "best_form_shape",
    ),
}
MISSING_C_EXPORTS = ("achromat_powers", "matrix_power", "system_seidel")
BOUND = tuple(name for names in MODULES.values() for name in names if name not in MISSING_C_EXPORTS)
PRECISIONS = ("", "_f32")
VALID_CASES = 2


def replay_rows() -> list[list[str]]:
    """Select two distinct valid core inputs per available function and precision."""
    counts = Counter()
    seen = set()
    rows = []
    for row in cases():
        name = CORE_NAMES[int(row[2])]
        key = (name, row[1])
        identity = (*key, row[4])
        if name in BOUND and row[6] == "0" and counts[key] < VALID_CASES and identity not in seen:
            rows.append(row)
            seen.add(identity)
            counts[key] += 1
    return rows


ROWS = replay_rows()


def test_part2_scope() -> None:
    """Given current C exports, when binding, then only the named three remain missing."""
    requested = set(chain.from_iterable(MODULES.values()))
    exported = {name.removesuffix("_f32") for name in _native.PROTOTYPES}
    require(requested - exported == set(MISSING_C_EXPORTS))
    for name in requested:
        for suffix in PRECISIONS:
            public_name = name + suffix
            if name in MISSING_C_EXPORTS:
                require(public_name not in rp.__all__)
                require(not hasattr(rp, public_name))
                require(name in _functions.SKIPPED)
            else:
                require(public_name in rp.__all__)
                require(callable(getattr(rp, public_name)))


def test_part2_replay_coverage() -> None:
    """Given generated Rust results, when selecting cases, then cover each twin twice."""
    counts = Counter((CORE_NAMES[int(row[2])], row[1]) for row in ROWS)
    require(set(counts) == {(name, precision) for name in BOUND for precision in ("f64", "f32")})
    require(all(count == VALID_CASES for count in counts.values()))


@pytest.mark.parametrize("row", ROWS, ids=[f"{r[1]}-{CORE_NAMES[int(r[2])]}-{r[3]}" for r in ROWS])
def test_part2_core_bits(row: list[str]) -> None:
    """Given Rust bits, when calling a binding, then return identical scalar or struct bits."""
    # Hex bit patterns come from one Rust core run by the gate, never hand-written.
    # The shared replay helper compares f32 using struct.pack("<f", value).
    check_core_bits(row)


@pytest.mark.parametrize("suffix", PRECISIONS)
@pytest.mark.parametrize(
    ("name", "args", "field", "position"),
    [
        ("thick_lens_matrix", [0.1, -0.1, 1.0, 0.0, 1.0], "lens_index", 3),
        ("thin_lens", [math.nan], "focal_length", 0),
        ("surface_seidel", [0.1, 1.0, 0.0, rp.Ray(0.1, 0.0), rp.Ray(0.0, 0.1)], "index_after", 2),
    ],
)
def test_part2_error_details(
    name: str,
    args: list[object],
    field: str,
    position: int,
    suffix: str,
) -> None:
    """Given invalid input in each module, when called, then copy that call's C detail."""
    function = getattr(rp, name + suffix)
    with pytest.raises(rp.InvalidInputError) as caught:
        function(*args)
    error = caught.value
    compare_native_error(name + suffix, args, error)
    require(error.status == ((position + 1) << 8) | 1)
    require(error.name == field)
    require(error.position == position)
    require(error.reason)
    snapshot = vars(error).copy()
    rp.propagation(1.0)
    with pytest.raises(rp.InvalidInputError):
        rp.best_form_shape(0.0, 0.0)
    require(vars(error) == snapshot)


@pytest.mark.parametrize("name", BOUND)
@pytest.mark.parametrize("suffix", PRECISIONS)
def test_part2_keyword_arguments(name: str, suffix: str) -> None:
    """Given Rust argument names, when using keywords, then match the positional result."""
    precision = "f32" if suffix else "f64"
    row = next(r for r in ROWS if CORE_NAMES[int(r[2])] == name and r[1] == precision)
    function = getattr(rp, name + suffix)
    require(
        list(inspect.signature(function).parameters)
        == [parameter for parameter, kind in _native.FUNCTIONS[name + suffix][0] if kind != "size"],
    )
    values = [
        struct.unpack(">d", bytes.fromhex(v))[0]
        for v in (row[4].split(";") if row[4] != "-" else [])
    ]
    remaining = iter(values)
    arguments = {}
    for parameter, kind in _native.FUNCTIONS[name + suffix][0]:
        if kind == "size":
            continue
        if parameter == "elements":
            arguments[parameter] = [
                rp.RayMatrix(*values[i : i + 4]) for i in range(0, len(values), 4)
            ]
        elif kind == "f":
            arguments[parameter] = next(remaining)
        else:
            arguments[parameter] = _native.PUBLIC_TYPES[kind](
                *(next(remaining) for _ in _native.FIELDS[kind].split()),
            )
    require(function(**arguments) == function(*arguments.values()))
