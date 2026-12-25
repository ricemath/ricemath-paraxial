#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay every available fixture call with Rust transport bits and error fields."""

import os
import re
import struct
from dataclasses import astuple, dataclass, is_dataclass, replace
from pathlib import Path
from unittest.mock import patch

import pyrmathparaxial as rp
from pyrmathparaxial import _errors, _functions
from pyrmathparaxial._native import Detail


def require(value: object, message: str = "replay check failed") -> None:
    """Keep replay checks active under optimized Python and the project lints."""
    if not value:
        raise AssertionError(message)


COLUMN_COUNT = 8
MATRIX_WIDTH = 4

# Transport order is the FUNCTION_NAMES order in wasm/src/lib.rs.
# Layout: f scalar, M matrix, R ray, C complex, W waist, S sums, L matrix list.
# The final tuple gives integer positions in the flattened transport arguments.
TABLE = (
    ("propagation", "f", ()),
    ("thin_lens", "f", ()),
    ("curved_mirror", "f", ()),
    ("curved_interface", "fff", ()),
    ("compose", "MM", ()),
    ("trace_ray", "MR", ()),
    ("determinant", "M", ()),
    ("rayleigh_range", "fff", ()),
    ("beam_radius", "fff", ()),
    ("wavefront_curvature", "ff", ()),
    ("gouy_phase", "ff", ()),
    ("divergence_half_angle", "fff", ()),
    ("waist_from_beam", "ffff", ()),
    ("transform_q", "MC", ()),
    ("waist_after_system", "MWfff", ()),
    ("g_parameter", "ff", ()),
    ("cavity_waist", "ffff", ()),
    ("gouy_phase_one_pass", "fff", ()),
    ("thick_lens_matrix", "fffff", ()),
    ("thick_lens_focal_length", "fffff", ()),
    ("thin_lens_image", "ff", ()),
    ("cardinal_points", "Mff", ()),
    ("surface_seidel", "fffRR", ()),
    ("mirror_spot_radii", "ffff", ()),
    ("system_matrix", "L", ()),
    ("mode_overlap", "CC", ()),
    ("mode_matching_distances", "fffff", ()),
    ("system_image", "Mf", ()),
    ("matrix_from_cardinal", "fffff", ()),
    ("round_trip_stability", "M", ()),
    ("round_trip_q", "M", ()),
    ("round_trip_gouy", "M", ()),
    ("rayleigh_range_m2", "ffff", ()),
    ("divergence_half_angle_m2", "ffff", ()),
    ("gouy_phase_hermite_gauss", "ffff", (2, 3)),
    ("gouy_phase_laguerre_gauss", "ffff", (2, 3)),
    ("abbe_number", "fff", ()),
    ("partial_dispersion", "ffff", ()),
    ("axial_colour", "ff", ()),
    ("achromat_powers", "fff", ()),
    ("secondary_spectrum", "fffff", ()),
    ("grin_medium", "ff", ()),
    ("matrix_power", "Mf", (4,)),
    ("real_refract", "fffR", ()),
    ("real_transfer", "fR", ()),
    ("system_seidel", "", (0, 1, 2, 3)),
    ("stop_shift_seidel", "Sf", ()),
    ("thin_lens_seidel", "ffffff", ()),
    ("best_form_shape", "ff", ()),
    ("hermite_gauss_amplitude", "ffffffff", (0, 1)),
    ("hermite_gauss_intensity", "ffffffff", (0, 1)),
    ("laguerre_gauss_amplitude", "ffffffff", (0, 1)),
    ("laguerre_gauss_intensity", "ffffffff", (0, 1)),
    ("elliptical_gauss_amplitude", "fffffffff", ()),
)
MISSING_C_EXPORTS = (
    "rayleigh_range_m2",
    "divergence_half_angle_m2",
    "gouy_phase_hermite_gauss",
    "gouy_phase_laguerre_gauss",
    "achromat_powers",
    "matrix_power",
    "system_seidel",
    "hermite_gauss_amplitude",
    "hermite_gauss_intensity",
    "laguerre_gauss_amplitude",
    "laguerre_gauss_intensity",
    "elliptical_gauss_amplitude",
)
MODE_NAMES = MISSING_C_EXPORTS[-5:]
FUNCTIONS = {
    name: (
        tuple(getattr(rp, name + suffix, None) for suffix in ("", "_f32")),
        layout,
        integers,
    )
    for name, layout, integers in TABLE
}
STRUCTURES = {
    "M": (rp.RayMatrix, 4),
    "R": (rp.Ray, 2),
    "C": (rp.Complex, 2),
    "W": (rp.Waist, 2),
    "S": (rp.SeidelSums, 5),
}


@dataclass(frozen=True)
class ReplayRow:
    """One validated native call, with binary64 transport values."""

    precision: str
    name: str
    label: str
    arguments: tuple[float, ...]
    expected: tuple[str, ...]
    status: int
    field: str


def bit_list(cell: str) -> tuple[str, ...]:
    """Validate a transport list without normalizing any expected bits."""
    if cell == "-":
        return ()
    values = tuple(cell.split(";"))
    require(all(re.fullmatch(r"[0-9a-f]{16}", value) for value in values), cell)
    return values


def decode_line(line: str) -> ReplayRow:
    """Decode an R line; reusable by concurrent replay tests."""
    cells = line.split("\t")
    require(len(cells) == COLUMN_COUNT, line)
    tag, precision, number, label, arguments, expected, status, field = cells
    require(tag == "R" and precision in {"f32", "f64"}, line)
    require(re.fullmatch(r"0|[1-9][0-9]*", number), line)
    require(re.fullmatch(r"0|[1-9][0-9]*", status), line)
    require(int(number) < len(TABLE), line)
    return ReplayRow(
        precision,
        TABLE[int(number)][0],
        label,
        tuple(struct.unpack(">d", bytes.fromhex(value))[0] for value in bit_list(arguments)),
        bit_list(expected),
        int(status),
        field,
    )


def replay_rows() -> tuple[list[ReplayRow], int]:
    """Require the gate's stream and validate its single terminal END count."""
    filename = os.environ.get("RICEMATH_PARAXIAL_RESULTS")
    if not filename:
        message = "RICEMATH_PARAXIAL_RESULTS must name the Rust fixture results"
        raise AssertionError(message)
    rows: list[ReplayRow] = []
    skipped_rows = 0
    count = None
    for line in Path(filename).read_text().splitlines():
        require(count is None, "row after END")
        if line.startswith("END "):
            require(re.fullmatch(r"END [1-9][0-9]*", line), line)
            count = int(line[4:])
        else:
            row = decode_line(line)
            # The five mode functions are not yet bound in Python (later task).
            if row.name in MODE_NAMES:
                skipped_rows += 1
            else:
                rows.append(row)
    if count is None:
        message = "missing END"
        raise AssertionError(message)
    require(len(rows) + skipped_rows == count, "R count differs from END")
    count = len(rows)
    return rows, count


def call_arguments(row: ReplayRow) -> list[object]:
    """Group flat transport arguments into public Python value types."""
    _, layout, integers = FUNCTIONS[row.name]
    values = [int(value) if i in integers else value for i, value in enumerate(row.arguments)]
    if layout == "L":
        require(len(values) % MATRIX_WIDTH == 0, "replay check failed")
        return [[rp.RayMatrix(*values[i : i + 4]) for i in range(0, len(values), 4)]]
    args = []
    position = 0
    for kind in layout:
        if kind == "f":
            args.append(values[position])
            position += 1
        else:
            cls, width = STRUCTURES[kind]
            args.append(cls(*values[position : position + width]))
            position += width
    require(position == len(values), row.label)
    return args


def compare_call(row: ReplayRow) -> str | None:
    """Compare one public call; return a diagnostic or None for equal/skipped rows."""
    if row.name in MISSING_C_EXPORTS:
        return None
    functions, _, _ = FUNCTIONS[row.name]
    function = functions[row.precision == "f32"]
    if not callable(function):
        raise TypeError(row.name)
    status, field, actual = 0, "-", ()
    try:
        result = function(*call_arguments(row))
        if is_dataclass(result) and not isinstance(result, type):
            result = astuple(result)
        values = result if isinstance(result, tuple) else (result,)
        actual = tuple(struct.pack(">d", value).hex() for value in values)
    except rp.ParaxialError as error:
        status, field = error.status, error.name or "-"
    if (status, field, actual) == (row.status, row.field, row.expected):
        return None
    return (
        f"{row.precision} {row.name} {row.label}: "
        f"status {status}/{row.status}, field {field}/{row.field}, "
        f"bits {actual}/{row.expected}"
    )


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when replayed through Python, then preserve bits and errors."""
    rows, _ = replay_rows()
    differences = [difference for row in rows if (difference := compare_call(row))]
    require(
        not differences,
        f"{len(differences)} differing rows; first ten:\n" + "\n".join(differences[:10]),
    )


def test_backend_is_pyo3_when_required() -> None:
    """Given PYRMATHPARAXIAL_REQUIRE_PYO3=1, when imported, then the replay runs through pyo3."""
    backend = vars(rp)["_backend"]
    if os.environ.get("PYRMATHPARAXIAL_REQUIRE_PYO3") != "1":
        require(backend is None or backend.__spec__.name == "pyrmathparaxial._native_pyo3")
        return
    require(backend is not None, "the pyo3 module pyrmathparaxial._native_pyo3 is not in use")
    require(backend.__spec__.name == "pyrmathparaxial._native_pyo3", backend.__spec__.name)
    # Every public function of the replay is the pyo3 function, not a ctypes wrapper.
    for name, (twins, _, _) in FUNCTIONS.items():
        for function in twins:
            if function is not None:
                require(function is getattr(backend, function.__name__), name)
                require(type(function).__name__ == "builtin_function_or_method", name)


def test_every_function_covered() -> None:
    """Given the stream, when counted, then cover every function and match END."""
    source = Path(__file__).resolve().parents[2] / "wasm/src/lib.rs"
    registry = source.read_text().split("];", 1)[0]
    require(
        tuple(re.findall(r'c"(\w+)"', registry)) == tuple(name for name, _, _ in TABLE),
        "replay table differs from the native function registry",
    )
    rows, count = replay_rows()
    require(len(rows) == count, "replay check failed")
    require(
        {(row.precision, row.name) for row in rows}
        == {(precision, name) for precision in ("f64", "f32") for name in FUNCTIONS if name not in MODE_NAMES},
        "every function must appear at both precisions",
    )


def test_missing_c_exports() -> None:
    """Given current bindings, when checked, then skip exactly seven unexported names."""
    missing = tuple(name for name, (twins, _, _) in FUNCTIONS.items() if not all(twins))
    require(missing == MISSING_C_EXPORTS, "replay check failed")
    require(tuple(_functions.SKIPPED) == MISSING_C_EXPORTS, "replay check failed")
    for name in MISSING_C_EXPORTS:
        require(FUNCTIONS[name][0] == (None, None), "replay check failed")


def test_results_environment_required() -> None:
    """Given an unset stream variable, when reading, then fail with its name."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_PARAXIAL_RESULTS", None)
        try:
            replay_rows()
        except AssertionError as error:
            require("RICEMATH_PARAXIAL_RESULTS" in str(error), "replay check failed")
        else:
            require(value=False, message="missing RICEMATH_PARAXIAL_RESULTS did not fail")


def test_comparison_detects_differences() -> None:
    """Given a valid row, when bits or error details differ, then report the mismatch."""
    rows, _ = replay_rows()
    valid = next(row for row in rows if row.status == 0 and row.name not in MISSING_C_EXPORTS)
    changed_bits = (f"{int(valid.expected[0], 16) ^ 1:016x}", *valid.expected[1:])
    invalid = next(row for row in rows if row.status and row.name not in MISSING_C_EXPORTS)
    for row in (
        replace(valid, expected=changed_bits),
        replace(invalid, status=invalid.status + 256),
        replace(invalid, field="incorrect_field"),
    ):
        difference = compare_call(row)
        require(difference and row.label in difference, "comparison missed a changed row")


def test_rare_status_codes_decode() -> None:
    """Given C rare statuses, when checked, then preserve exception type and details."""
    header = (Path(__file__).resolve().parents[2] / "capi/include/ricemath_paraxial.h").read_text()
    # The ctypes layer raises its own classes; with the pyo3 module in use, rp names pyo3 classes.
    for constant, kind_name, exception in (
        ("NULL_POINTER", "null_pointer", _errors.NullPointerError),
        ("PANIC", "panic", _errors.PanicError),
        ("UNKNOWN_ERROR", "unknown_error", _errors.UnknownError),
    ):
        match = re.search(rf"#define RM_PARAXIAL_{constant} (\d+)", header)
        require(match is not None, constant)
        kind = int(match[1])
        for position in (0, 1, 7):
            status = kind + 256 * position
            detail = Detail()
            detail.code, detail.field, detail.reason = status, b"out", b"synthetic failure"
            try:
                _errors.check(status, detail)
            except _errors.ParaxialError as error:
                require(type(error) is exception, constant)
                # The same error class name is public in the package, whichever layer is in use.
                require(hasattr(rp, type(error).__name__), constant)
                require(
                    (error.status, int(error.kind), error.kind_name) == (status, kind, kind_name),
                )
                require(error.position == (position - 1 if position else None))
                require((error.name, error.reason) == ("out", "synthetic failure"))
                require(error.expected is None and error.found is None and error.index is None)
                require(error.expected_value is None and error.found_value is None)
            else:
                message = f"{constant} did not raise"
                raise AssertionError(message)
