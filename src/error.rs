//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error. A structured input (a matrix, a ray, a complex
//! number, a waist) is one argument: its name is the name of the argument.

use core::fmt;

use crate::float::Float;
use crate::types::{Ray, RayMatrix};

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a waist radius
    /// that is not positive, a focal length of 0, or a matrix with an infinite element).
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example the
    /// cardinal points of an afocal system, the image of an object in the focal plane, the mode
    /// of an unstable cavity, or a result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`] with a reason.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be greater than 0"))
    }
}

/// Checks that `v` is finite and not 0.
pub(crate) fn check_non_zero<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v.abs() > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must not be 0"))
    }
}

/// Checks that each element of the matrix `m` is finite.
pub(crate) fn check_matrix<T: Float>(name: &'static str, m: RayMatrix<T>) -> Result<(), Error> {
    if m.a.is_finite() && m.b.is_finite() && m.c.is_finite() && m.d.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "each element must be finite"))
    }
}

/// Checks that the height and the slope of the ray `r` are finite.
pub(crate) fn check_ray<T: Float>(name: &'static str, r: Ray<T>) -> Result<(), Error> {
    if r.height.is_finite() && r.slope.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "the height and the slope must be finite"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result that is
/// infinite, for example above the largest value of the type, or NaN).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

/// Checks the fields of a structured result: [`Error::NoValue`] when one of them is not
/// finite (design point C3: the whole result has no value).
pub(crate) fn fields<T: Float>(values: &[T]) -> Result<(), Error> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(no_value(
            "a field of the result is not a finite value of the type",
        ))
    }
}

/// Returns the matrix `m` when each element is finite, else [`Error::NoValue`].
pub(crate) fn matrix_value<T: Float>(m: RayMatrix<T>) -> Result<RayMatrix<T>, Error> {
    fields(&[m.a, m.b, m.c, m.d])?;
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_finite, check_matrix, check_non_zero, check_positive, check_ray, fields,
        matrix_value, no_value, value,
    };
    use crate::types::{Ray, RayMatrix};

    #[test]
    fn checks() {
        assert_eq!(check_finite("z", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("z", f32::NAN),
            Err(Error::InvalidInput { name: "z", .. })
        ));
        assert_eq!(check_positive("wavelength", 1e-30_f32), Ok(()));
        for bad in [0.0, -1e-300, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_positive("wavelength", bad),
                Err(Error::InvalidInput {
                    name: "wavelength",
                    ..
                })
            ));
        }
        assert_eq!(check_non_zero("focal_length", -1e-30_f64), Ok(()));
        for bad in [0.0_f32, -0.0, f32::NAN, f32::NEG_INFINITY] {
            assert!(check_non_zero("focal_length", bad).is_err());
        }
    }

    #[test]
    fn structured_checks() {
        let m = RayMatrix::new(1.0_f64, 2.0, 3.0, 4.0);
        assert_eq!(check_matrix("m", m), Ok(()));
        assert_eq!(matrix_value(m), Ok(m));
        let bad = RayMatrix::new(1.0_f64, 2.0, f64::INFINITY, 4.0);
        assert!(matches!(
            check_matrix("m", bad),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert!(matches!(matrix_value(bad), Err(Error::NoValue { .. })));
        assert_eq!(check_ray("ray", Ray::new(0.5_f32, -0.25)), Ok(()));
        assert!(check_ray("ray", Ray::new(0.5_f32, f32::NAN)).is_err());
        assert_eq!(fields(&[1.0_f64, -2.0]), Ok(()));
        assert!(fields(&[1.0_f64, f64::NAN]).is_err());
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "distance",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input distance: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
