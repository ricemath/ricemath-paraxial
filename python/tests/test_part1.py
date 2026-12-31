#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native core results, prove Python signatures, bits, and isolated errors."""

import ast
import ctypes as ct
import dataclasses
import inspect
import os
import re
import struct
import subprocess
import sys
from collections import Counter
from pathlib import Path

import pyrmathparaxial as rp
import pytest
from pyrmathparaxial import _functions, _native


def require(value: object) -> None:
    """Keep test checks active with all-rule linting and optimized Python."""
    if not value:
        raise AssertionError


MIN_VALID_CASES = 2
ROOT = Path(__file__).resolve().parents[2]
CORE_NAMES = re.findall(
    r'c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text().split("];", 1)[0]
)


def test_exports() -> None:
    """Given the C header, when binding, then match prototypes aside from deferred exports."""
    header = (ROOT / "capi/include/ricemath_paraxial.h").read_text()
    names = set(re.findall("rm_paraxial_(\\w+)\\(", header))
    # These seven have C exports; their Python wrappers stay on a later row.
    deferred = {name + suffix for name in _functions.SKIPPED for suffix in ("", "_f32")}
    # The forms of this language come with its own task; retain checks for bound forms.
    deferred |= {
        name
        for name in names
        for suffix in ("_f32", "_ratio", "_i64")
        if name.endswith(suffix)
        and name.removesuffix(suffix) in names
        and name not in _native.PROTOTYPES
    }
    # The measured-input prototypes (propagate) sit in the second header.
    extra = (ROOT / "capi/include/ricemath_paraxial_uncertain.h").read_text()
    names.add("note_text")
    for base in re.findall("rm_paraxial_(\\w+)_propagate\\(", extra):
        if base not in deferred:
            names.add(base + "_propagate")
    require(deferred <= set(names))
    require({name for name in names if name not in deferred} == set(_native.PROTOTYPES))
    stub = ast.parse((ROOT / "python/pyrmathparaxial/__init__.pyi").read_text())
    signatures = {
        node.name: node for node in stub.body if isinstance(node, ast.FunctionDef)
    }
    for node in stub.body:
        if isinstance(node, ast.Assign) and isinstance(node.value, ast.Name):
            for target in node.targets:
                if isinstance(target, ast.Name) and node.value.id in signatures:
                    signatures[target.id] = signatures[node.value.id]
    for name in _functions.FUNCTIONS:
        require(
            list(inspect.signature(getattr(rp, name)).parameters)
            == [arg.arg for arg in signatures[name].args.args],
        )
    require(
        set(rp.__all__)
        <= set(signatures)
        | {name + "_f32" for name in signatures}
        | {node.name for node in stub.body if isinstance(node, ast.ClassDef)}
        | {
            alias.asname or alias.name
            for node in stub.body
            if isinstance(node, ast.ImportFrom)
            for alias in node.names
        },
    )
    require(f'version = "{rp.__version__}"' in (ROOT / "Cargo.toml").read_text())


def test_missing_library() -> None:
    """Given an explicit missing library, when importing, then name both lookup places."""
    missing = str(ROOT / "target/nonexistent-python-library")
    result = subprocess.run(  # The child only imports the local package.
        [sys.executable, "-c", "import pyrmathparaxial"],
        env={**os.environ, "RICEMATH_PARAXIAL_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    require(result.returncode != 0)
    require("LibraryNotFoundError" in result.stderr)
    require(missing in result.stderr)
    require(str(ROOT / "target/release") in result.stderr)


def cases() -> list[list[str]]:
    """Read hex bit patterns produced by one run of the Rust core, never typed values."""
    return [
        line.split("\t")
        for line in Path(os.environ["RICEMATH_PARAXIAL_RESULTS"])
        .read_text()
        .splitlines()
        if line.startswith("R\t")
        and CORE_NAMES[int(line.split("\t")[2])] not in _functions.SKIPPED
    ]


@pytest.mark.parametrize("row", cases())
def test_core_bits(row: list[str]) -> None:
    """Given a core call, when calling Python, then preserve bits or C error details."""
    _, precision, function, _, inputs, outputs, status, field = row
    name = CORE_NAMES[int(function)]
    name += "_f32" if precision == "f32" else ""
    values = [
        struct.unpack(">d", bytes.fromhex(v))[0]
        for v in (inputs.split(";") if inputs != "-" else [])
    ]
    inputs, _outputs_native, _suffix = _native.FUNCTIONS[name]
    args = []
    remaining = iter(values)
    for parameter, kind in inputs:
        if kind == "size":
            continue
        if parameter == "elements":
            args.append(
                [rp.RayMatrix(*values[i : i + 4]) for i in range(0, len(values), 4)]
            )
        elif kind == "f":
            args.append(next(remaining))
        elif kind in {"u", "i"}:
            args.append(int(next(remaining)))
        else:
            cls = _native.PUBLIC_TYPES[kind]
            args.append(cls(*(next(remaining) for _ in _native.FIELDS[kind].split())))
    if int(status):
        with pytest.raises(rp.ParaxialError) as caught:
            getattr(rp, name)(*args)
        error = caught.value
        compare_native_error(name, args, error)
        require(error.kind == int(status) & 255)
        require(error.name == ("" if field == "-" else field))
        require(error.reason)
        require(
            error.position == ((error.status >> 8) - 1 if error.status >> 8 else None)
        )
        return
    result = getattr(rp, name)(*args)
    result = dataclasses.astuple(result) if dataclasses.is_dataclass(result) else result
    result = result if isinstance(result, tuple) else (result,)
    expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in outputs.split(";")]
    fmt = "<f" if precision == "f32" else "<d"
    require(
        [struct.pack(fmt, v) for v in result]
        == [struct.pack(fmt, v) for v in expected],
    )


def test_missing_exports() -> None:
    """Given the fixed scope, when C exports change, then review the missing list."""
    require(
        set(CORE_NAMES) - {n.removesuffix("_f32") for n in _functions.FUNCTIONS}
        == set(_functions.SKIPPED),
    )
    require(
        tuple(_functions.SKIPPED)
        == (
            "rayleigh_range_m2",
            "divergence_half_angle_m2",
            "gouy_phase_hermite_gauss",
            "gouy_phase_laguerre_gauss",
            "achromat_powers",
            "matrix_power",
            "system_seidel",
        ),
    )


def compare_native_error(
    name: str,
    args: list[object],
    error: rp.ParaxialError,
) -> None:
    """Compare an exception with fresh native caller-owned detail and numeric flags."""
    inputs, outputs_native, suffix = _native.FUNCTIONS[name]
    detail, native_args = _native.Detail(), []
    public = iter(args)
    for parameter, kind in inputs:
        if kind == "size":
            native_args.append(len(args[0]))
            continue
        value = next(public)
        if kind not in {"f", "u", "i"}:
            native = _native.STRUCTS[kind, suffix]
            value = (
                (native * len(value))(*(native(*dataclasses.astuple(v)) for v in value))
                if parameter == "elements"
                else ct.byref(native(*dataclasses.astuple(value)))
            )
        native_args.append(value)
    code = getattr(_native.LIB, "rm_paraxial_" + name)(
        *native_args,
        *(ct.byref(t()) for t in outputs_native),
        ct.byref(detail),
    )
    require(
        (error.status, error.name, error.reason)
        == (code, detail.field.decode(), detail.reason.decode()),
    )
    require(isinstance(error, ValueError if code & 255 == 1 else ArithmeticError))
    for bit, number in enumerate(
        ["expected", "found", "index", "expected_value", "found_value"],
    ):
        require(
            getattr(error, number)
            == (getattr(detail, number) if detail.set & (1 << bit) else None),
        )


def test_public_annotations() -> None:
    """Given public types and callables, when inspected, then expose usable annotations."""
    for cls in _native.PUBLIC_TYPES.values():
        require(all(field.type is float for field in dataclasses.fields(cls)))
        value = cls(*([1.0] * len(dataclasses.fields(cls))))
        with pytest.raises(dataclasses.FrozenInstanceError):
            setattr(value, dataclasses.fields(cls)[0].name, 2.0)
    for function in _functions.FUNCTIONS.values():
        require(
            inspect.signature(function).return_annotation is not inspect.Signature.empty
        )


def test_core_coverage() -> None:
    """Given Rust replay inputs, when counted, then every binding has two valid cases."""
    counts = Counter(
        CORE_NAMES[int(row[2])] + ("_f32" if row[1] == "f32" else "")
        for row in cases()
        if row[6] == "0"
    )
    require(set(counts) == set(_functions.FUNCTIONS))
    require(min(counts.values()) >= MIN_VALID_CASES)
