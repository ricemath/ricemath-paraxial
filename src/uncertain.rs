//! Numbers with an uncertainty: the types of the `_u` and `_propagate` calls.
//!
//! A plain call takes plain numbers and does not change. A `_u` call takes one [`Measured`]
//! (value, standard deviation) for each real input, in the order of the plain call, and gives an
//! [`Uncertain`] result. The value has the bits of the plain result. The standard deviation comes
//! from the exact partial derivatives: `var = sum_ij g_i g_j u_i u_j r_ij`, with `r` the
//! correlation matrix (identity when none is given). A standard deviation of 0 is an exact input.
//! A nominal value within 2 standard deviations of the edge of its range gives the result with a
//! `near_limit` [`Warning`] that names the input. A nominal value outside the range is an error,
//! as in the plain call.

use crate::error::Error;
use crate::float::Float;
use core::fmt;

pub use crate::uncertain_many::PropagatedMany;

/// The shared measured-value types of `ricemath-core`, the same types in each ricemath library.
pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Uncertain, Unavailable, Warning, WarningKind};


/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN. `input` is empty when not known.
    BadStdDev {
        /// The name of the input.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not positive
    /// semidefinite.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl From<num_core::measured::UncertainError> for UncertainError {
    /// Same input names and reasons as the shared error.
    fn from(e: num_core::measured::UncertainError) -> Self {
        use num_core::measured::UncertainError as Core;
        match e {
            Core::BadStdDev { input } => Self::BadStdDev { input },
            Core::BadCorrelation { reason } => Self::BadCorrelation { reason },
            Core::Unavailable(u) => Self::Unavailable(u),
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` call with one output: the output and the full gradient (the
/// partial derivative of the output with respect to each input, also of an exact input).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivatives, in the order of the inputs.
    pub gradient: [T; N],
}

/// Check the standard deviations (finite, not negative), naming the input.
pub(crate) fn check_std<T: Float, const N: usize>(
    std_devs: [T; N],
    names: [&'static str; N],
) -> Result<[f64; N], UncertainError> {
    let mut u = [0.0; N];
    for ((out, s), input) in u.iter_mut().zip(std_devs).zip(names) {
        if !(s.is_finite() && s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input });
        }
        *out = s.to_f64();
    }
    Ok(u)
}

/// Check a correlation matrix: symmetric, diagonal 1, positive semidefinite.
pub(crate) fn check_correlation<T: Float, const N: usize>(
    r: &[[T; N]; N],
) -> Result<[[f64; N]; N], UncertainError> {
    let mut a = [[0.0; N]; N];
    for (out, row) in a.iter_mut().zip(r) {
        for (dest, value) in out.iter_mut().zip(row) {
            let x = value.to_f64();
            if !x.is_finite() {
                return Err(UncertainError::BadCorrelation {
                    reason: "has an element that is not finite",
                });
            }
            *dest = x;
        }
    }
    for (i, row) in a.iter().enumerate() {
        if row.get(i).copied() != Some(1.0) {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal element other than 1",
            });
        }
        for (other, x) in a.iter().zip(row).take(i) {
            if Some(x) != other.get(i) {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not symmetric",
                });
            }
        }
    }
    // Cholesky with a tolerance: a zero pivot needs a zero rest of its column.
    let tol = 1e-12;
    let invalid = UncertainError::BadCorrelation {
        reason: "is not positive semidefinite",
    };
    let mut l = [[0.0_f64; N]; N];
    for (j, row) in a.iter().enumerate() {
        let pivot = *l.get(j).ok_or(invalid)?;
        let mut d = *row.get(j).ok_or(invalid)?;
        for x in pivot.iter().take(j) {
            d -= x * x;
        }
        if d < -tol {
            return Err(invalid);
        }
        if d <= tol {
            for (input, lower) in a.iter().zip(&l).skip(j + 1) {
                let mut s = *input.get(j).ok_or(invalid)?;
                for (x, y) in lower.iter().zip(pivot).take(j) {
                    s -= x * y;
                }
                if s.abs() > 1e-6 {
                    return Err(invalid);
                }
            }
        } else {
            let p = Float::sqrt(d);
            *l.get_mut(j).and_then(|row| row.get_mut(j)).ok_or(invalid)? = p;
            for (input, lower) in a.iter().zip(l.iter_mut()).skip(j + 1) {
                let mut s = *input.get(j).ok_or(invalid)?;
                for (x, y) in lower.iter().zip(pivot).take(j) {
                    s -= x * y;
                }
                *lower.get_mut(j).ok_or(invalid)? = s / p;
            }
        }
    }
    Ok(a)
}

/// The standard deviation of the output from the gradient. Terms of an exact input are skipped.
pub(crate) fn propagate_std<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut var = 0.0;
    for (i, (&gi, &ui)) in g.iter().zip(u).enumerate() {
        if ui == 0.0 {
            continue;
        }
        for (j, (&gj, &uj)) in g.iter().zip(u).enumerate() {
            if uj == 0.0 {
                continue;
            }
            let rij = match r {
                Some(m) => m.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0),
                None if i == j => 1.0,
                None => 0.0,
            };
            var += gi * gj * ui * uj * rij;
        }
    }
    if var > 0.0 { Float::sqrt(var) } else { 0.0 }
}

/// The first input with a positive range whose nominal value is within 2 standard deviations of
/// the edge 0.
pub(crate) fn near_limit<const N: usize>(
    v: &[f64; N],
    u: &[f64; N],
    positive: [bool; N],
    names: [&'static str; N],
) -> Option<Warning> {
    v.iter()
        .zip(u)
        .zip(positive)
        .zip(names)
        .find_map(|(((&value, &std_dev), positive), input)| {
            (positive && std_dev > 0.0 && value - 2.0 * std_dev <= 0.0).then_some(Warning {
                kind: WarningKind::NearLimit,
                input,
            })
        })
}

/// The data of a call with one output.
pub(crate) struct Call<T, const N: usize> {
    pub value: T,
    pub grad: [f64; N],
    pub v: [f64; N],
    pub u: [f64; N],
    pub positive: [bool; N],
    pub names: [&'static str; N],
}

/// Build the result of a `_u` call (`full` false) or a `_propagate` call (`full` true).
pub(crate) fn finish<T: Float, const N: usize>(
    c: &Call<T, N>,
    r: Option<&[[f64; N]; N]>,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let no_slope = UncertainError::Unavailable(Unavailable {
        reason: "the derivative is not finite",
    });
    if c.grad
        .iter()
        .zip(c.u)
        .any(|(g, u)| !g.is_finite() && (full || u > 0.0))
    {
        return Err(no_slope);
    }
    let s = propagate_std(&c.grad, &c.u, r);
    if !s.is_finite() {
        return Err(no_slope);
    }
    let mut gradient = [T::ZERO; N];
    for (out, g) in gradient.iter_mut().zip(c.grad) {
        *out = T::from_f64(if g.is_finite() { g } else { 0.0 });
    }
    Ok(Propagated {
        output: Uncertain {
            value: c.value,
            std_dev: T::from_f64(s),
            warning: near_limit(&c.v, &c.u, c.positive, c.names),
        },
        gradient,
    })
}
