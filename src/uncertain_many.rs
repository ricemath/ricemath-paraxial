//! The engine of the `_u` and `_propagate` forms of functions with several outputs, and of one
//! output. The type [`PropagatedMany`] is re-exported from `crate::uncertain`.

use crate::error::Error;
use crate::float::Float;
use crate::uncertain::{
    Call, Field, Measured, Propagated, Unavailable, UncertainError, check_correlation, check_std,
    finish, propagate_std,
};

/// The result of a `_propagate` call with more outputs: each output (or the reason it is
/// unavailable) and the full gradient of each output (zero for an unavailable output).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropagatedMany<T, const N: usize, const M: usize> {
    /// The outputs, in the order of the plain result.
    pub outputs: [Field<T>; M],
    /// `gradient[k][i]` is the partial derivative of output `k` with respect to input `i`.
    pub gradient: [[T; N]; M],
}

/// A pole quantity: its value and gradient.
pub(crate) type PoleFn<const N: usize> = fn([f64; N]) -> (f64, [f64; N]);

/// How a function with `N` real inputs and `M` outputs is calculated.
pub(crate) struct Spec<const N: usize, const M: usize> {
    pub names: [&'static str; N],
    /// The input has the range `x > edge`.
    pub positive: [bool; N],
    /// The edge of the range of each input with `positive`.
    pub edge: [f64; N],
    /// A quantity whose zero is a pole of the outputs: its value and gradient from the inputs.
    pub pole: Option<PoleFn<N>>,
}

/// Run a function with several outputs for the `_u` and `_propagate` forms.
pub(crate) fn run_many<T: Float, const N: usize, const M: usize>(
    spec: &Spec<N, M>,
    gradient_of: impl Fn([f64; N], [f64; M]) -> [[f64; N]; M],
    plain: Result<[T; M], Error>,
    x: [T; N],
    std_devs: [T; N],
    correlation: Option<&[[T; N]; N]>,
    full: bool,
) -> Result<PropagatedMany<T, N, M>, UncertainError> {
    let u = check_std(std_devs, spec.names)?;
    let r = match correlation {
        Some(m) => Some(check_correlation(m)?),
        None => None,
    };
    let values = plain?;
    let v = x.map(Float::to_f64);
    let grads = gradient_of(v, values.map(Float::to_f64));
    // Within 2 standard deviations of a pole the slope changes sign: no correct +/-.
    let at_pole = spec.pole.is_some_and(|f| {
        let (q, g) = f(v);
        let s = propagate_std(&g, &u, r.as_ref());
        s > 0.0 && q.abs() <= 2.0 * s
    });
    let mut shifted = v;
    for (s, e) in shifted.iter_mut().zip(spec.edge) {
        *s -= e;
    }
    let mut outputs = [Err(Unavailable { reason: "" }); M];
    let mut gradient = [[T::ZERO; N]; M];
    let mut reason = Unavailable {
        reason: "a denominator is within 2 standard deviations of 0 (a pole)",
    };
    let mut any = false;
    for ((slot, row), (&value, &grad)) in outputs
        .iter_mut()
        .zip(gradient.iter_mut())
        .zip(values.iter().zip(&grads))
    {
        if at_pole {
            *slot = Err(reason);
            continue;
        }
        let call = Call {
            value,
            grad,
            v: shifted,
            u,
            positive: spec.positive,
            names: spec.names,
        };
        match finish(&call, r.as_ref(), full) {
            Ok(p) => {
                *slot = Ok(p.output);
                *row = p.gradient;
                any = true;
            }
            Err(UncertainError::Unavailable(why)) => {
                reason = why;
                *slot = Err(why);
            }
            Err(e) => return Err(e),
        }
    }
    if !any {
        return Err(UncertainError::Unavailable(reason));
    }
    Ok(PropagatedMany { outputs, gradient })
}

/// Split measured inputs into values and standard deviations.
pub(crate) fn split_measured<T: Float, const N: usize>(m: [Measured<T>; N]) -> ([T; N], [T; N]) {
    (m.map(|input| input.value()), m.map(|input| input.std_dev()))
}

/// The one output of a call with one output.
pub(crate) fn single<T: Float, const N: usize>(
    p: PropagatedMany<T, N, 1>,
) -> Result<Propagated<T, N>, UncertainError> {
    let [out] = p.outputs;
    let [gradient] = p.gradient;
    match out {
        Ok(output) => Ok(Propagated { output, gradient }),
        Err(u) => Err(UncertainError::Unavailable(u)),
    }
}
