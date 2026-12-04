"""Given native core results, prove Python signatures, bits, and isolated errors."""

import ast
import dataclasses
import inspect
import os
from pathlib import Path
import re
import struct
import subprocess
import sys

import pytest

import ricemath_paraxial as rp
from ricemath_paraxial import _functions, _native

ROOT = Path(__file__).resolve().parents[2]


def test_exports() -> None:
    """Given the C header, when binding, then preserve every export and stub signature."""
    header = (ROOT / "capi/include/ricemath_paraxial.h").read_text()
    assert set(re.findall(r"rm_paraxial_(\w+)\(", header)) == set(_native.PROTOTYPES)
    stub = ast.parse((ROOT / "python/ricemath_paraxial/__init__.pyi").read_text())
    signatures = {node.name: node for node in stub.body if isinstance(node, ast.FunctionDef)}
    for name in _functions.FUNCTIONS:
        assert list(inspect.signature(getattr(rp, name)).parameters) == [
            arg.arg for arg in signatures[name].args.args
        ]
    assert set(rp.__all__) <= set(signatures) | {
        node.name for node in stub.body if isinstance(node, ast.ClassDef)
    } | {alias.asname or alias.name for node in stub.body if isinstance(node, ast.ImportFrom)
         for alias in node.names}
    assert f'version = "{rp.__version__}"' in (ROOT / "Cargo.toml").read_text()


def test_missing_library() -> None:
    """Given an explicit missing library, when importing, then name both lookup places."""
    missing = str(ROOT / "target/nonexistent-python-library")
    result = subprocess.run(  # The child only imports the local package.
        [sys.executable, "-c", "import ricemath_paraxial"],
        env={**os.environ, "RICEMATH_PARAXIAL_LIB": missing},
        capture_output=True, text=True, check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert missing in result.stderr
    assert str(ROOT / "target/release") in result.stderr


def cases() -> list[list[str]]:
    """Read hex bit patterns produced by one run of the Rust core, never typed values."""
    return [line.split("\t") for line in Path(os.environ["RICEMATH_PARAXIAL_RESULTS"])
            .read_text().splitlines() if line.startswith("R\t")]


@pytest.mark.parametrize("row", cases())
def test_core_bits(row: list[str]) -> None:
    """Given a core call, when calling Python, then preserve bits or C error details."""
    _, precision, function, _, inputs, outputs, status, field = row
    name = _functions.CORE_NAMES[int(function)]
    if name in _functions.SKIPPED:
        return
    name += "_f32" if precision == "f32" else ""
    values = [struct.unpack(">d", bytes.fromhex(v))[0] for v in inputs.split(";")]
    args = _functions.arguments(name, values)
    if int(status):
        with pytest.raises(rp.ParaxialError) as caught:
            getattr(rp, name)(*args)
        error = caught.value
        assert error.kind == int(status) & 255
        assert error.name == ("" if field == "-" else field)
        assert error.reason
        assert error.position == ((error.status >> 8) - 1 if error.status >= 256 else None)
        return
    result = getattr(rp, name)(*args)
    result = dataclasses.astuple(result) if dataclasses.is_dataclass(result) else result
    result = result if isinstance(result, tuple) else (result,)
    expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in outputs.split(";")]
    fmt = "<f" if precision == "f32" else "<d"
    assert [struct.pack(fmt, v) for v in result] == [struct.pack(fmt, v) for v in expected]
