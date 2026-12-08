# Copyright (c) 2026 Kevin J. Rice
"""Given the pyo3 module, its error classes and statuses match the ctypes layer."""

import importlib.machinery
import importlib.util
import os
import pathlib
import sys
import tomllib
from types import ModuleType

import pytest
from pyrmathparaxial import _errors, _native

ROOT = pathlib.Path(__file__).resolve().parents[3]
FIELDS = ("expected", "found", "index", "expected_value", "found_value")
# Statuses of each kind, with and without an argument position, and kinds the ctypes layer maps.
STATUSES = (1, 1 + 256, 1 + 3 * 256, 2, 3, 3 + 2 * 256, 4, 5)


def require(value: object, message: str = "pyo3 check failed") -> None:
    """Keep checks active under optimized Python and the project lints."""
    if not value:
        raise AssertionError(message)


def load_native() -> ModuleType:
    """Load the built extension once under its package name pyrmathparaxial._native_pyo3."""
    loaded = sys.modules.get("pyrmathparaxial._native_pyo3")
    if isinstance(loaded, ModuleType):
        return loaded
    path = os.environ.get("PYRMATHPARAXIAL_PYO3_LIB")
    if not path:
        pytest.fail("PYRMATHPARAXIAL_PYO3_LIB names no built pyo3 module")
    name = "pyrmathparaxial._native_pyo3"
    loader = importlib.machinery.ExtensionFileLoader(name, path)
    spec = importlib.util.spec_from_file_location(name, path, loader=loader)
    if spec is None:
        pytest.fail("no module spec for the built pyo3 module")
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[name] = module
    return module


NATIVE = load_native()
# The test hooks of the module are private names; read them from its namespace.
RAISE_STATUS = vars(NATIVE)["_raise_status"]
RAISE_ERROR = vars(NATIVE)["_raise_error"]


def detail(field: bytes, reason: bytes, mask: int = 0) -> _native.Detail:
    """Make a ctypes detail with the given field, reason and set mask."""
    value = _native.Detail()
    value.field, value.reason, value.set = field, reason, mask
    value.expected, value.found, value.index = 7, 8, 9
    value.expected_value, value.found_value = 1.5, 2.5
    return value


def caught(call: object, *args: object) -> BaseException:
    """Return the exception that a call raises."""
    with pytest.raises((_errors.ParaxialError, NATIVE.ParaxialError)) as info:
        call(*args)  # type: ignore[operator]
    return info.value


def test_error_classes_match_the_ctypes_layer() -> None:
    """Each class has the same name, base class names and fields as in _errors.py."""
    for name, cls in _errors.EXCEPTIONS.items():
        ours = getattr(NATIVE, name)
        require(
            ours.__name__ == name,
        )
        require(
            [base.__name__ for base in ours.__bases__] == [base.__name__ for base in cls.__bases__],
        )
    require(
        [(k.name, k.value) for k in NATIVE.ErrorKind]
        == [(k.name, k.value) for k in _errors.ErrorKind],
    )
    for cls in (*_errors.EXCEPTIONS.values(),):
        if not issubclass(cls, Exception):
            continue
        for mask in (0, 0b11111, 0b10101):
            expected = vars(cls(1 + 256, detail(b"z", b"r", mask)))
            found = vars(getattr(NATIVE, cls.__name__)(1 + 256, detail(b"z", b"r", mask)))
            require(
                {k: str(v) for k, v in found.items()} == {k: str(v) for k, v in expected.items()},
            )
    require(
        issubclass(NATIVE.InvalidInputError, ValueError),
    )
    require(
        issubclass(NATIVE.NoValueError, ArithmeticError),
    )


def test_status_maps_to_the_same_error_class() -> None:
    """Each C status raises the class and status field that check of _errors.py raises."""
    for status in STATUSES:
        expected = caught(_errors.check, status, detail(b"z", b"why"))
        found = caught(RAISE_STATUS, status, "z", "why")
        require(
            type(found).__name__ == type(expected).__name__,
        )
        require(
            isinstance(found, NATIVE.ParaxialError),
        )
        require(
            found.status == expected.status == status,
        )
        require(
            (found.kind_name, found.position, found.name, found.reason)
            == (
                expected.kind_name,
                expected.position,
                expected.name,
                expected.reason,
            ),
        )
        require(
            str(found) == str(expected),
        )


@pytest.mark.parametrize(
    ("kind", "inputs", "status", "name"),
    [
        ("invalid_input", "x,z", 1 + 2 * 256, "InvalidInputError"),
        ("invalid_input", "z", 1 + 256, "InvalidInputError"),
        ("invalid_input", "x", 1, "InvalidInputError"),
        ("invalid_input", "", 1, "InvalidInputError"),
        ("no_value", "x,z", 2, "NoValueError"),
    ],
)
def test_rust_error_maps_as_the_c_status(kind: str, inputs: str, status: int, name: str) -> None:
    """A Rust error raises the class and status that the ctypes layer gives its C status."""
    found = caught(RAISE_ERROR, kind, inputs)
    field = found.name.encode()
    expected = caught(_errors.check, status, detail(field, found.reason.encode()))
    require(
        type(found).__name__ == type(expected).__name__ == name,
    )
    require(
        found.status == expected.status == status,
    )
    require(
        found.position == expected.position,
    )


@pytest.mark.parametrize("status", [0, 6, 255, 256])
def test_status_without_a_class_is_an_error(status: int) -> None:
    """A status with no error class raises RuntimeError, as check raises nothing or fails."""
    with pytest.raises(RuntimeError, match="no error class"):
        RAISE_STATUS(status, "z", "r")


def test_pyo3_package_builds_outside_the_root_workspace() -> None:
    """The package has its own Cargo.lock and the root workspace excludes it."""
    package = ROOT / "python" / "pyo3"
    require(
        (package / "Cargo.lock").is_file(),
    )
    manifest = tomllib.loads((package / "Cargo.toml").read_text())
    require(
        "workspace" in manifest,
    )
    require(
        manifest["lib"]["crate-type"] == ["cdylib"],
    )
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    require(
        root["workspace"]["exclude"] == ["python/pyo3"],
    )
    members = root["workspace"].get("members", [])
    pyo3 = pathlib.PurePosixPath("python/pyo3")
    require(
        not any(pyo3.match(member) for member in members),
    )


def test_pyo3_crate_has_no_unsafe() -> None:
    """The pyo3 crate forbids unsafe code and has no unsafe block."""
    package = ROOT / "python" / "pyo3"
    for source in (package / "src").rglob("*.rs"):
        require(
            "unsafe" not in source.read_text(),
        )
    require(
        'unsafe_code = "forbid"' in (package / "Cargo.toml").read_text(),
    )
