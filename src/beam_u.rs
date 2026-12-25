//! Numbers with an uncertainty for `waist_after_system` and `mode_matching_distances`
//! (`_u` and `_propagate` forms).
//!
//! The plain functions do not change. The derivatives are exact (forward-mode derivatives of the
//! plain formula); the value is the plain result, bit for bit. These items are re-exported from
//! `crate::beam`.
//!
//! `mode_matching_distances` has a square root that is 0 at the edge of its range
//! (`focal_length = f0`). There an output is unavailable when an input with a standard deviation
//! above 0 has an infinite slope; near the edge the result carries the `near_limit` warning.

use crate::beam::{mode_matching_distances, waist_after_system};
use crate::cardinal_u::PropagatedField;
use crate::cardinal_u::{Ctx, D, checked, field, inputs, split};
use crate::float::Float;
use crate::types::{RayMatrix, Waist};
use crate::uncertain::{Field, Measured, Propagated, UncertainError, Warning, WarningKind};

/// The outputs of [`waist_after_system_u`] and [`waist_after_system_propagate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaistFields<F> {
    /// The output waist radius.
    pub radius: F,
    /// The output waist position, relative to the output plane.
    pub position: F,
}

/// The outputs of [`mode_matching_distances_u`] and [`mode_matching_distances_propagate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistanceFields<F> {
    /// The distance from the input waist to the lens.
    pub distance_in: F,
    /// The distance from the lens to the output waist.
    pub distance_out: F,
}

const WAIST_NAMES: [&str; 9] = [
    "m.a",
    "m.b",
    "m.c",
    "m.d",
    "waist_radius",
    "waist_position",
    "wavelength",
    "index_in",
    "index_out",
];

fn waist_core<T: Float>(
    x: [T; 9],
    s: [T; 9],
    r: Option<&[[T; 9]; 9]>,
    full: bool,
) -> Result<WaistFields<PropagatedField<T, 9>>, UncertainError> {
    let (u, rr) = checked(s, WAIST_NAMES, r)?;
    let out = waist_after_system(
        RayMatrix::new(x[0], x[1], x[2], x[3]),
        Waist::new(x[4], x[5]),
        x[6],
        x[7],
        x[8],
    )?;
    let xf = x.map(Float::to_f64);
    let [a, b, c, d, w0, pos, lam, n_in, n_out] = inputs(xf);
    let pi = D::constant(core::f64::consts::PI);
    let zr1 = ((pi * n_in) * w0) * (w0 / lam);
    // q1 = -position + i zR1; q2 = (a q1 + b) / (c q1 + d)
    let (q1r, q1i) = (-pos, zr1);
    let (nr, ni) = (a * q1r + b, a * q1i);
    let (dr, di) = (c * q1r + d, c * q1i);
    let den = dr * dr + di * di;
    let re = (nr * dr + ni * di) / den;
    let im = (ni * dr - nr * di) / den;
    let radius = (lam / (pi * n_out)).sqrt() * im.sqrt();
    let position = -re;
    let ctx = Ctx {
        x: xf,
        u,
        positive: [false, false, false, false, true, false, true, true, true],
        names: WAIST_NAMES,
        r: rr.as_ref(),
        full,
    };
    let edge = |p: PropagatedField<T, 9>| {
        p.map(|mut p: Propagated<T, 9>| {
            let sd =
                im.g.iter()
                    .zip(u)
                    .map(|(g, s)| (g * s) * (g * s))
                    .sum::<f64>()
                    .sqrt();
            if p.output.warning.is_none() && im.v - 2.0 * sd <= 0.0 {
                p.output.warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: "m.a",
                });
            }
            p
        })
    };
    Ok(WaistFields {
        radius: edge(ctx.one(out.radius, radius)),
        position: edge(ctx.one(out.position, position)),
    })
}

const MATCH_NAMES: [&str; 5] = [
    "waist_in",
    "waist_out",
    "focal_length",
    "wavelength",
    "index",
];

fn match_core<T: Float>(
    x: [T; 5],
    s: [T; 5],
    r: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<DistanceFields<PropagatedField<T, 5>>, UncertainError> {
    let (u, rr) = checked(s, MATCH_NAMES, r)?;
    let (v1, v2) = mode_matching_distances(x[0], x[1], x[2], x[3], x[4])?;
    let xf = x.map(Float::to_f64);
    let [w_in, w_out, f, lam, n] = inputs(xf);
    let pi = D::constant(core::f64::consts::PI);
    let one = D::constant(1.0);
    let f0 = ((pi * n) * w_in) * (w_out / lam);
    let gap = f - f0;
    let xx = gap.sqrt() * f.sqrt() * (one + f0 / f).sqrt();
    let d1 = f + (w_in / w_out) * xx;
    let d2 = f + (w_out / w_in) * xx;
    let ctx = Ctx {
        x: xf,
        u,
        positive: [true; 5],
        names: MATCH_NAMES,
        r: rr.as_ref(),
        full,
    };
    let edge = |p: PropagatedField<T, 5>| {
        p.map(|mut p: Propagated<T, 5>| {
            let sd = gap
                .g
                .iter()
                .zip(u)
                .map(|(g, s)| (g * s) * (g * s))
                .sum::<f64>()
                .sqrt();
            if p.output.warning.is_none() && gap.v - 2.0 * sd <= 0.0 {
                p.output.warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: "focal_length",
                });
            }
            p
        })
    };
    Ok(DistanceFields {
        distance_in: edge(ctx.one(v1, d1)),
        distance_out: edge(ctx.one(v2, d2)),
    })
}

/// The output waist of a system with measured inputs.
/// Use it when the matrix, the input waist or the medium has an uncertainty.
///
/// Same inputs, in the same order, as [`waist_after_system`], with the four matrix elements
/// first and the waist as radius and position; each is a [`Measured`]. Each value is the plain
/// result. A `near_limit` warning shows an output q whose imaginary part is within 2 standard
/// deviations of 0, or an input that is within 2 standard deviations of its range.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses.
///
/// # Examples
/// ```
/// use ricemath_paraxial::beam::waist_after_system_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let w = Measured::new(0.001_f64, 1e-5).unwrap();
/// let m = [e(1.0), e(0.5), e(0.0), e(1.0)];
/// let r = waist_after_system_u(m, w, e(0.0), e(1e-6), e(1.0), e(1.0)).unwrap();
/// assert!((r.radius.unwrap().std_dev - 1e-5).abs() < 1e-8);
/// ```
///
/// # See also
/// [`waist_after_system`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `waist_after_system`.
/// Source not complete yet: same as `waist_after_system`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn waist_after_system_u<T: Float>(
    m: [Measured<T>; 4],
    waist_radius: Measured<T>,
    waist_position: Measured<T>,
    wavelength: Measured<T>,
    index_in: Measured<T>,
    index_out: Measured<T>,
) -> Result<WaistFields<Field<T>>, UncertainError> {
    let (x, s) = split([
        m[0],
        m[1],
        m[2],
        m[3],
        waist_radius,
        waist_position,
        wavelength,
        index_in,
        index_out,
    ]);
    let r = waist_core(x, s, None, false)?;
    Ok(WaistFields {
        radius: field(r.radius),
        position: field(r.position),
    })
}

/// The output waist with the full gradient of each output: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`waist_after_system_u`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`waist_after_system_u`]; [`UncertainError::BadCorrelation`] for a bad matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::beam::waist_after_system_propagate;
/// let x = [1.0_f64, 0.5, 0.0, 1.0, 0.001, 0.0, 1e-6, 1.0, 1.0];
/// let r = waist_after_system_propagate(x, [0.0; 9], None).unwrap();
/// assert!(r.radius.unwrap().output.value > 0.0);
/// ```
///
/// # See also
/// [`waist_after_system`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `waist_after_system`.
/// Source not complete yet: same as `waist_after_system`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn waist_after_system_propagate<T: Float>(
    values: [T; 9],
    std_devs: [T; 9],
    correlation: Option<[[T; 9]; 9]>,
) -> Result<WaistFields<PropagatedField<T, 9>>, UncertainError> {
    waist_core(values, std_devs, correlation.as_ref(), true)
}

/// The mode matching distances of a lens, with measured inputs.
/// Use it when a waist, the focal length or the medium has an uncertainty.
///
/// Same inputs, in the same order, as [`mode_matching_distances`]; each is a [`Measured`]. Each
/// value is the plain result. A field is unavailable when an input with a standard deviation
/// above 0 has an infinite slope, at `focal_length` equal to the matching threshold. A
/// `near_limit` warning shows a focal length within 2 standard deviations of that threshold.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses.
///
/// # Examples
/// ```
/// use ricemath_paraxial::beam::mode_matching_distances_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let f = Measured::new(10.0_f64, 1e-3).unwrap();
/// let r = mode_matching_distances_u(e(1e-3), e(2e-3), f, e(1e-6), e(1.0)).unwrap();
/// assert!(r.distance_in.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`mode_matching_distances`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `mode_matching_distances`.
/// Source not complete yet: same as `mode_matching_distances`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn mode_matching_distances_u<T: Float>(
    waist_in: Measured<T>,
    waist_out: Measured<T>,
    focal_length: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
) -> Result<DistanceFields<Field<T>>, UncertainError> {
    let (x, s) = split([waist_in, waist_out, focal_length, wavelength, index]);
    let r = match_core(x, s, None, false)?;
    Ok(DistanceFields {
        distance_in: field(r.distance_in),
        distance_out: field(r.distance_out),
    })
}

/// The mode matching distances with the full gradient of each output: `values`, `std_devs` and
/// an optional correlation matrix, in the order of [`mode_matching_distances_u`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`mode_matching_distances_u`]; [`UncertainError::BadCorrelation`] for a bad matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::beam::mode_matching_distances_propagate;
/// let x = [1e-3_f64, 2e-3, 10.0, 1e-6, 1.0];
/// let r = mode_matching_distances_propagate(x, [0.0; 5], None).unwrap();
/// assert!(r.distance_out.unwrap().output.value > 0.0);
/// ```
///
/// # See also
/// [`mode_matching_distances`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `mode_matching_distances`.
/// Source not complete yet: same as `mode_matching_distances`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn mode_matching_distances_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<DistanceFields<PropagatedField<T, 5>>, UncertainError> {
    match_core(values, std_devs, correlation.as_ref(), true)
}
