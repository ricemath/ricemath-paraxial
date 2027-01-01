# Copyright (c) 2026 Kevin J. Rice
"""Given the pyo3 module, its functions match the ctypes layer.

The checks cover names, signatures, results, errors, buffer inputs, the import fallback of the
package and the .pyi stubs.
"""

import ast
import importlib
import importlib.machinery
import importlib.util
import inspect
import math
import os
import pathlib
import sys
from array import array
from collections.abc import Callable
from dataclasses import astuple, fields
from types import ModuleType, SimpleNamespace

import pyrmathparaxial
import pytest
from pyrmathparaxial import _errors, _functions, _native

ROOT = pathlib.Path(__file__).resolve().parents[3]
NAME = "pyrmathparaxial._native_pyo3"
# Scalar inputs that give results and errors (NaN, zero, negative, out of domain).
SCALARS = (math.nan, math.inf, 0.0, -1.0, 0.5, 2.0)
ERROR_FIELDS = ("status", "name", "reason", "position", "expected", "found", "kind_name")


def require(value: object, message: str = "pyo3 parity check failed") -> None:
    """Keep checks active under optimized Python and the project lints."""
    if not value:
        raise AssertionError(message)


def load_native() -> ModuleType:
    """Load the built extension once under its package name pyrmathparaxial._native_pyo3."""
    if isinstance(sys.modules.get(NAME), ModuleType):
        return sys.modules[NAME]
    path = os.environ.get("PYRMATHPARAXIAL_PYO3_LIB")
    if not path:
        pytest.fail("PYRMATHPARAXIAL_PYO3_LIB names no built pyo3 module")
    loader = importlib.machinery.ExtensionFileLoader(NAME, path)
    spec = importlib.util.spec_from_file_location(NAME, path, loader=loader)
    if spec is None:
        pytest.fail("no module spec for the built pyo3 module")
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[NAME] = module
    return module


NATIVE = load_native()


def outcome(call: Callable[..., object], *args: object) -> tuple[object, ...]:
    """Return the result of a call as plain values, or the class and fields of its exception."""
    try:
        result = call(*args)
    except (_errors.ParaxialError, NATIVE.ParaxialError) as error:
        return (
            "error",
            type(error).__name__,
            str(error),
            *(getattr(error, f) for f in ERROR_FIELDS),
        )
    except (TypeError, ValueError) as error:
        return ("python error", type(error).__name__, str(error))
    plain = astuple(result) if hasattr(result, "__dataclass_fields__") else result
    return ("value", repr(plain))


def arguments(name: str, module: object, scalar: float) -> list[object]:
    """Make the arguments of a function: each float and each struct field is ``scalar``."""
    inputs, _, _ = _native.FUNCTIONS[name]
    values: list[object] = []
    for parameter, kind in inputs:
        if kind == "size":
            continue
        if kind == "f":
            values.append(scalar)
            continue
        if kind in {"u", "i"}:  # an order: a whole number near the scalar
            whole = int(scalar) if abs(scalar) < 1e6 else 1
            values.append(abs(whole) if kind == "u" else whole)
            continue
        cls = getattr(module, kind)
        value = cls(*[scalar] * len(fields(cls)))
        values.append([value, value] if parameter == "elements" else value)
    return values


def test_public_names_have_the_same_signature() -> None:
    """Each public name of the ctypes layer exists in the pyo3 module with the same signature."""
    for name, function in _functions.FUNCTIONS.items():
        ours = getattr(NATIVE, name)
        expected = [
            (p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()
        ]
        found = [(p.name, p.kind, p.default) for p in inspect.signature(ours).parameters.values()]
        require(found == expected, f"{name}: {found} != {expected}")
    require(
        all(
            name + "_f32" in _functions.FUNCTIONS
            for name in _functions.FUNCTIONS
            if not name.endswith("_f32")
        ),
    )
    for name, cls in _native.PUBLIC_TYPES.items():
        require(
            [f.name for f in fields(getattr(NATIVE, name))] == [f.name for f in fields(cls)],
            name,
        )
    for name in _errors.EXCEPTIONS:
        require(hasattr(NATIVE, name), name)


@pytest.mark.parametrize("scalar", SCALARS)
def test_functions_raise_the_same_error_classes(scalar: float) -> None:
    """Each function gives the same value, or raises the same class, status and message."""
    errors = 0
    for name, function in _functions.FUNCTIONS.items():
        expected = outcome(
            function,
            *arguments(name, SimpleNamespace(**_native.PUBLIC_TYPES), scalar),
        )
        found = outcome(getattr(NATIVE, name), *arguments(name, NATIVE, scalar))
        require(found == expected, f"{name}({scalar}): {found} != {expected}")
        errors += expected[0] == "error"
    if math.isnan(scalar):
        require(errors == len(_functions.FUNCTIONS), "every function rejects NaN input")


def test_too_many_elements_has_the_same_detail() -> None:
    """More than 64 elements raises the same error with the same expected and found numbers."""
    for suffix in ("", "_f32"):
        found = outcome(
            getattr(NATIVE, "system_matrix" + suffix),
            [NATIVE.RayMatrix(1, 0, 0, 1)] * 65,
        )
        expected = outcome(
            _functions.FUNCTIONS["system_matrix" + suffix],
            [_native.PUBLIC_TYPES["RayMatrix"](1, 0, 0, 1)] * 65,
        )
        require(found == expected, f"{found} != {expected}")
        require(found[1] == "InvalidInputError")


@pytest.mark.parametrize(("suffix", "item"), [("", "d"), ("_f32", "f")])
def test_slice_inputs_use_the_buffer_protocol(suffix: str, item: str) -> None:
    """A bytes object, an array.array and a memoryview give the ctypes result."""
    data = array(item, [1.0, 0.5, 0.0, 1.0, 1.0, 0.0, -0.25, 1.0, 0.5, 0.25, -1.0, 1.5])
    ours, theirs = (
        getattr(NATIVE, "system_matrix" + suffix),
        _functions.FUNCTIONS["system_matrix" + suffix],
    )
    for value in (data.tobytes(), bytearray(data.tobytes()), data, memoryview(data), array(item)):
        found, expected = outcome(ours, value), outcome(theirs, value)
        require(found == expected, f"{value!r}: {found} != {expected}")
        require(found[0] == "value")
    matrices = [_native.PUBLIC_TYPES["RayMatrix"](*data[k : k + 4]) for k in range(0, len(data), 4)]
    require(outcome(ours, data) == outcome(theirs, matrices))


@pytest.mark.parametrize(("suffix", "item", "other"), [("", "d", "f"), ("_f32", "f", "d")])
def test_bad_buffer_is_rejected(suffix: str, item: str, other: str) -> None:
    """A wrong item type, a non-contiguous buffer or a partial matrix raise the ctypes error."""
    ours, theirs = (
        getattr(NATIVE, "system_matrix" + suffix),
        _functions.FUNCTIONS["system_matrix" + suffix],
    )
    data = array(item, [1.0, 0.0, 0.0, 1.0] * 2)
    for value in (
        array(other, [1.0, 0.0, 0.0, 1.0]),
        array("i", [1, 0, 0, 1]),
        memoryview(data)[::2],
        data.tobytes()[:-1],
        array(item, [1.0, 0.0, 0.0]),
    ):
        found, expected = outcome(ours, value), outcome(theirs, value)
        require(found == expected, f"{value!r}: {found} != {expected}")
        require(found[0] == "python error", f"{value!r}: {found}")


def reload_package(native: ModuleType | None) -> ModuleType:
    """Run ``import pyrmathparaxial`` again with the pyo3 module present or absent."""
    vars(pyrmathparaxial).pop("_native_pyo3", None)
    sys.modules[NAME] = native  # type: ignore[assignment]
    return importlib.reload(pyrmathparaxial)


def test_pyo3_module_is_used_when_present() -> None:
    """With the pyo3 module present, the package functions and classes come from it."""
    try:
        package = reload_package(NATIVE)
        for name in _functions.FUNCTIONS:
            require(
                getattr(getattr(package, name), "__wrapped__", getattr(package, name))
                is getattr(NATIVE, name),
                name,
            )
        for name in (*_native.PUBLIC_TYPES, *_errors.EXCEPTIONS):
            require(getattr(package, name) is getattr(NATIVE, name), name)
        require(package.__version__ == _native.LIB.rm_paraxial_version().decode())
        require(sorted(package.__all__) == sorted(reload_package(None).__all__))
    finally:
        reload_package(None)
        sys.modules[NAME] = NATIVE


def test_ctypes_fallback_when_pyo3_is_absent() -> None:
    """With the pyo3 module absent, the package functions come from the ctypes layer."""
    try:
        package = reload_package(None)
        for name, function in _functions.FUNCTIONS.items():
            require(
                getattr(getattr(package, name), "__wrapped__", getattr(package, name)) is function,
                name,
            )
        require(package.InvalidInputError is _errors.InvalidInputError)
    finally:
        sys.modules[NAME] = NATIVE


def test_stubs_match_the_module() -> None:
    """Each public function of the pyo3 module has a stub with the same parameter names."""
    tree = ast.parse((ROOT / "python" / "pyrmathparaxial" / "__init__.pyi").read_text())
    stubs: dict[str, list[str]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            stubs[node.name] = [a.arg for a in node.args.args]
        elif isinstance(node, ast.Assign) and isinstance(node.value, ast.Name):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    stubs[target.id] = stubs[node.value.id]
    classes = {n.name for n in tree.body if isinstance(n, ast.ClassDef)}
    for name, value in vars(NATIVE).items():
        if name.startswith("_"):
            continue
        if callable(value) and not isinstance(value, type):
            params = list(inspect.signature(value).parameters)
            require(stubs.get(name) == params, f"stub {name}: {stubs.get(name)} != {params}")
    require(set(_native.PUBLIC_TYPES) <= classes)


def test_public_number_forms_on_pyo3() -> None:
    """Given the compiled backend, when using exact inputs, then select the C ratio form."""
    try:
        package = reload_package(NATIVE)
        result = package.g_parameter(1, 2)
        require(type(result).__name__ == "Fraction")
        require(result.numerator == -1 and result.denominator == 1)
        require(package.g_parameter(2**53 + 1, 1).numerator == -(2**53))
        with pytest.raises(ValueError, match="exact"):
            package.propagation(2**53 + 1)
        with pytest.raises(package.InvalidInputError):
            package.thin_lens(0)
        with pytest.raises(TypeError):
            package.propagation(distance=True)
    finally:
        reload_package(None)
        sys.modules[NAME] = NATIVE
