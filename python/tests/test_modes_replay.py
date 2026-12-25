#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given rows of tests/data/modes.tsv, when replayed through Python, then match the oracle."""

import sys
from pathlib import Path

import pyrmathparaxial as rp

DATA = Path(__file__).resolve().parents[2] / "tests/data/modes.tsv"
INTEGER_COUNT = {
    "hermite_gauss_amplitude": (0, 1),
    "hermite_gauss_intensity": (0, 1),
    "laguerre_gauss_amplitude": (0, 1),
    "laguerre_gauss_intensity": (0, 1),
    "elliptical_gauss_amplitude": (),
}


def rows() -> list[tuple[str, list[float], float, float, float]]:
    """Read the data rows: name, arguments, real part, imaginary part, scale."""
    found = []
    for line in DATA.read_text().splitlines():
        if line.startswith("#") or not line:
            continue
        cells = line.split("\t")
        arguments = [float(v) for v in cells[1].split(";")]
        found.append((cells[0], arguments, float(cells[2]), float(cells[3]), float(cells[6])))
    return found


def test_mode_rows_replay() -> None:
    """Given the oracle rows, when called, then every part is within 256 eps scale."""
    data = rows()
    assert len(data) >= 300
    names = set()
    for name, arguments, want_re, want_im, scale in data:
        integers = INTEGER_COUNT[name]
        call = [int(v) if i in integers else v for i, v in enumerate(arguments)]
        result = getattr(rp, name)(*call)
        bound = 256 * sys.float_info.epsilon * scale
        if name.endswith("_amplitude"):
            assert isinstance(result, rp.Complex), name
            assert abs(result.re - want_re) <= bound, (name, arguments)
            assert abs(result.im - want_im) <= bound, (name, arguments)
        else:
            assert abs(result - want_re) <= bound, (name, arguments)
        names.add(name)
    assert names == set(INTEGER_COUNT)


def test_mode_error_and_f32() -> None:
    """Given a negative waist, when called, then raise; the f32 form returns a Complex."""
    try:
        rp.hermite_gauss_amplitude(0, 0, 0.0, 0.0, 0.0, -1.0, 1e-6, 1.0)
    except rp.InvalidInputError:
        pass
    else:
        raise AssertionError("a negative waist must raise")
    result = rp.laguerre_gauss_amplitude_f32(0, 0, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0)
    assert abs(result.re - 797.88) < 0.1
    assert result.im == 0.0
