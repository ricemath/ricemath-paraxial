//! The pyo3 extension module `pyrmathparaxial._native_pyo3`: the exception classes of the ctypes
//! layer (`python/pyrmathparaxial/_errors.py`) and one mapping from each Rust error to them.
//!
//! A class has the same name, bases, fields and status number as in `_errors.py`. The status
//! number is the C status: the kind in the low byte and the one-based argument position above it.
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyDict;
use ricemath_paraxial::Error;

mod functions;
mod keep;

/// Kind of `Error::InvalidInput`, as `RM_PARAXIAL_INVALID_INPUT` of the C library.
pub const INVALID_INPUT: i32 = 1;
/// Kind of `Error::NoValue`, as `RM_PARAXIAL_NO_VALUE`.
pub const NO_VALUE: i32 = 2;
/// Kind of a null pointer argument, as `RM_PARAXIAL_NULL_POINTER`.
pub const NULL_POINTER: i32 = 3;
/// Kind of a caught panic, as `RM_PARAXIAL_PANIC`.
pub const PANIC: i32 = 4;
/// Kind of an error variant unknown to this version, as `RM_PARAXIAL_UNKNOWN_ERROR`.
pub const UNKNOWN_ERROR: i32 = 5;

/// The class names in kind order: the class of kind `k` is at index `k - 1`, as in `check` of
/// `_errors.py`.
const CLASSES: [&str; 5] = [
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The Python source of the classes. They are Python classes because an exception class of the
/// ctypes layer has two bases (for example `ParaxialError` and `ValueError`).
const CLASS_SOURCE: &core::ffi::CStr = cr#"
from dataclasses import make_dataclass
from enum import IntEnum

ErrorKind = IntEnum("ErrorKind", "INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR")
_KIND_NAMES = ("ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error")


def _text(value):
    return value.decode() if isinstance(value, bytes) else str(value)


class ParaxialError(Exception):
    """A native failure with its code, argument position, and available numbers."""

    def __init__(self, status, detail):
        """Copy the detail so later calls cannot change this error."""
        self.status, self.kind = status, ErrorKind(status & 255)
        kind = status & 255
        self.kind_name = _KIND_NAMES[kind] if kind < len(_KIND_NAMES) else "unknown"
        self.name, self.reason = _text(detail.field), _text(detail.reason)
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(["expected", "found", "index", "expected_value", "found_value"]):
            setattr(self, name, getattr(detail, name) if detail.set & (1 << bit) else None)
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


_FIELDS = {
    "RayMatrix": "a b c d",
    "Ray": "height slope",
    "Complex": "re im",
    "Waist": "radius position",
    "Image": "distance magnification",
    "CardinalPoints": (
        "power front_focal_point back_focal_point front_principal_point "
        "back_principal_point front_nodal_point back_nodal_point"
    ),
    "SeidelSums": "spherical coma astigmatism petzval distortion",
}
for _name, _fields in _FIELDS.items():
    globals()[_name] = make_dataclass(
        _name, [(f, float) for f in _fields.split()], frozen=True, module="pyrmathparaxial"
    )
"#;

/// The module made from `CLASS_SOURCE`, made once.
static CLASS_MODULE: PyOnceLock<Py<PyModule>> = PyOnceLock::new();

/// The module that holds the exception classes.
fn classes(py: Python<'_>) -> PyResult<&Bound<'_, PyModule>> {
    CLASS_MODULE
        .get_or_try_init(py, || {
            PyModule::from_code(
                py,
                CLASS_SOURCE,
                c"_native_pyo3.py",
                c"pyrmathparaxial._native_pyo3",
            )
            .map(Bound::unbind)
        })
        .map(|module| module.bind(py))
}

/// The C status of a Rust error, as `error_code` of the C library: the kind, plus 256 times the
/// one-based position of the argument `name` in `inputs` when it is there.
#[must_use]
pub fn status(error: &Error, inputs: &[&str]) -> i32 {
    match error {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|input| input == name)
            .and_then(|k| i32::try_from(k + 1).ok())
            .and_then(|k| k.checked_mul(256)?.checked_add(INVALID_INPUT))
            .unwrap_or(INVALID_INPUT),
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// The argument name and the reason of a Rust error, as the `field` and `reason` of the C detail.
#[must_use]
pub fn fields(error: &Error) -> (&'static str, &'static str) {
    match error {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } => ("", reason),
        _ => ("", "unknown error"),
    }
}

/// The exception of a C status: the class that `check` of `_errors.py` raises for it.
///
/// # Errors
/// A Python error when the module has no class for the status (status 0 or a kind above 5).
pub fn status_error(py: Python<'_>, status: i32, field: &str, reason: &str) -> PyResult<PyErr> {
    detail_error(py, status, field, reason, None, None)
}

/// The exception of a C status with the optional `expected` and `found` numbers of the C detail.
///
/// # Errors
/// A Python error when the module has no class for the status (status 0 or a kind above 5).
pub fn detail_error(
    py: Python<'_>,
    status: i32,
    field: &str,
    reason: &str,
    expected: Option<u64>,
    found: Option<u64>,
) -> PyResult<PyErr> {
    let kind = usize::try_from(status & 255).unwrap_or(0);
    let Some(class) = kind.checked_sub(1).and_then(|k| CLASSES.get(k)) else {
        return Err(PyRuntimeError::new_err(format!(
            "status {status} has no error class"
        )));
    };
    let module = classes(py)?;
    let detail = py.import("types")?.getattr("SimpleNamespace")?.call(
        (),
        Some(&{
            let kwargs = PyDict::new(py);
            kwargs.set_item("field", field)?;
            kwargs.set_item("reason", reason)?;
            kwargs.set_item(
                "set",
                u32::from(expected.is_some()) | (u32::from(found.is_some()) << 1),
            )?;
            kwargs.set_item("expected", expected.unwrap_or(0))?;
            kwargs.set_item("found", found.unwrap_or(0))?;
            kwargs
        }),
    )?;
    let value = module.getattr(*class)?.call1((status, detail))?;
    Ok(PyErr::from_value(value))
}

/// The exception of a Rust error: the same class and status as the ctypes layer raises for the C
/// status of the same error.
///
/// # Errors
/// A Python error when the exception cannot be made.
pub fn to_pyerr(py: Python<'_>, error: &Error, inputs: &[&str]) -> PyResult<PyErr> {
    let (field, reason) = fields(error);
    status_error(py, status(error, inputs), field, reason)
}

/// Raise the exception of a C status (test hook of the mapping by status).
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, status: i32, field: &str, reason: &str) -> PyResult<()> {
    Err(status_error(py, status, field, reason)?)
}

/// Raise the exception of a Rust error (test hook): `kind` is `"invalid_input"` (argument `z`)
/// or `"no_value"`; `inputs` are the argument names of the C function, separated by commas.
#[pyfunction]
#[pyo3(name = "_raise_error")]
fn raise_error(py: Python<'_>, kind: &str, inputs: &str) -> PyResult<()> {
    let error = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "z",
            reason: "must be finite",
        },
        "no_value" => Error::NoValue {
            reason: "the cavity is not stable",
        },
        _ => {
            return Err(PyRuntimeError::new_err(format!(
                "no Rust error of kind {kind}"
            )));
        }
    };
    let names: Vec<&str> = inputs.split(',').collect();
    Err(to_pyerr(py, &error, &names)?)
}

/// The module `pyrmathparaxial._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let classes = classes(py)?;
    for name in ["ErrorKind", "ParaxialError", "NearLimitWarning"].iter().chain(CLASSES.iter()) {
        module.add(*name, classes.getattr(*name)?)?;
    }
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_error, module)?)?;
    functions::add(module)
}
