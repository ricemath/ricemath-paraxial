//! Numbers with an uncertainty for `gouy_phase_one_pass`, `cavity_waist` and `mirror_spot_radii`
//! (`_u` and `_propagate` forms).
//!
//! The plain functions do not change. The derivatives are exact; the value is the plain result,
//! bit for bit. At the symmetric confocal point (`g1 = g2 = 0`) the slope depends on the
//! direction: an output is unavailable there, and within 2 standard deviations of it, when a
//! length or a curvature has a standard deviation above 0. The result carries the `near_limit`
//! warning when the nominal point is within 2 standard deviations of the edge of stability.
//! These items are re-exported from `crate::cavity`.

use crate::cardinal_u::PropagatedField;
use crate::cardinal_u::{Ctx, D, checked, field, inputs, split};
use crate::cavity::{cavity_waist, gouy_phase_one_pass, mirror_spot_radii};
use crate::float::Float;
use crate::uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};

const DIRECTION: &str = "the slope depends on the direction at the confocal point";

/// The outputs of [`cavity_waist_u`] and [`cavity_waist_propagate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CavityWaistFields<F> {
    /// The waist radius.
    pub radius: F,
    /// The waist position, from mirror 1 toward mirror 2.
    pub position: F,
}

/// The outputs of [`mirror_spot_radii_u`] and [`mirror_spot_radii_propagate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpotFields<F> {
    /// The spot radius on mirror 1.
    pub spot_1: F,
    /// The spot radius on mirror 2.
    pub spot_2: F,
}

/// The shared terms of a cavity, as derivative numbers.
struct Geo<const N: usize> {
    l: D<N>,
    g1: D<N>,
    g2: D<N>,
    p: D<N>,
    q: D<N>,
    den: D<N>,
    u1: D<N>,
    confocal: bool,
    trap: bool,
}

fn sigma<const N: usize>(d: &D<N>, u: &[f64; N]) -> f64 {
    d.g.iter()
        .zip(u)
        .map(|(g, s)| (g * s) * (g * s))
        .sum::<f64>()
        .sqrt()
}

fn geo<const N: usize>(x: [f64; N], u: [f64; N], full: bool) -> Geo<N> {
    let i = inputs(x);
    let one = D::constant(1.0);
    let (l, c1, c2) = (i[0], i[1], i[2]);
    let u1 = l * c1;
    let u2 = l * c2;
    let (g1, g2) = (one - u1, one - u2);
    let s = u1 + u2;
    let m = u1 * u2;
    let q = s - m;
    let den = s - (m + m);
    let confocal = g1.v == 0.0 && g2.v == 0.0;
    let (s1, s2) = (sigma(&g1, &u), sigma(&g2, &u));
    let trap = if confocal {
        full || s1 > 0.0 || s2 > 0.0
    } else {
        s1 > 0.0 && s2 > 0.0 && g1.v.abs() <= 2.0 * s1 && g2.v.abs() <= 2.0 * s2
    };
    Geo {
        l,
        g1,
        g2,
        p: g1 * g2,
        q,
        den,
        u1,
        confocal,
        trap,
    }
}

const NAMES4: [&str; 4] = ["length", "curvature_1", "curvature_2", "wavelength"];
const NAMES3: [&str; 3] = ["length", "curvature_1", "curvature_2"];

/// Add the stability warning when the nominal point is within 2 standard deviations of the edge.
fn edge<T: Float, const N: usize>(
    g: &Geo<N>,
    u: &[f64; N],
    mut r: Propagated<T, N>,
) -> Propagated<T, N> {
    if r.output.warning.is_none()
        && !g.confocal
        && (g.p.v - 2.0 * sigma(&g.p, u) <= 0.0 || g.q.v - 2.0 * sigma(&g.q, u) <= 0.0)
    {
        r.output.warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "length",
        });
    }
    r
}

fn pf<T: Float, const N: usize>(
    g: &Geo<N>,
    u: &[f64; N],
    r: PropagatedField<T, N>,
) -> PropagatedField<T, N> {
    if g.trap {
        return Err(Unavailable { reason: DIRECTION });
    }
    r.map(|p| edge(g, u, p))
}

fn gouy_core<T: Float>(
    x: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let (u, rr) = checked(s, NAMES3, r)?;
    let value = gouy_phase_one_pass(x[0], x[1], x[2])?;
    let xf = x.map(Float::to_f64);
    let g = geo(xf, u, full);
    let d = if g.confocal {
        D::constant(core::f64::consts::FRAC_PI_2)
    } else {
        let root = g.p.sqrt();
        let signed = if g.g1.v < 0.0 { -root } else { root };
        D::atan2(g.q.sqrt(), signed)
    };
    let ctx = Ctx {
        x: xf,
        u,
        positive: [true, false, false],
        names: NAMES3,
        r: rr.as_ref(),
        full,
    };
    pf(&g, &u, ctx.one(value, d)).map_err(UncertainError::Unavailable)
}

fn waist_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<CavityWaistFields<PropagatedField<T, 4>>, UncertainError> {
    let (u, rr) = checked(s, NAMES4, r)?;
    let w = cavity_waist(x[0], x[1], x[2], x[3])?;
    let xf = x.map(Float::to_f64);
    let g = geo(xf, u, full);
    let lam = inputs(xf)[3];
    let k = (lam * g.l) / D::constant(core::f64::consts::PI);
    let (radius, position) = if g.confocal {
        ((k * D::constant(0.5)).sqrt(), g.l * D::constant(0.5))
    } else {
        (
            (k * ((g.p.sqrt() * g.q.sqrt()) / g.den.abs())).sqrt(),
            (g.l * (g.g2 * g.u1)) / g.den,
        )
    };
    let ctx = Ctx {
        x: xf,
        u,
        positive: [true, false, false, true],
        names: NAMES4,
        r: rr.as_ref(),
        full,
    };
    Ok(CavityWaistFields {
        radius: pf(&g, &u, ctx.one(w.radius, radius)),
        position: pf(&g, &u, ctx.one(w.position, position)),
    })
}

fn spots_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<SpotFields<PropagatedField<T, 4>>, UncertainError> {
    let (u, rr) = checked(s, NAMES4, r)?;
    let (v1, v2) = mirror_spot_radii(x[0], x[1], x[2], x[3])?;
    let xf = x.map(Float::to_f64);
    let g = geo(xf, u, full);
    let lam = inputs(xf)[3];
    let k = (lam * g.l) / D::constant(core::f64::consts::PI);
    let (s1, s2) = if g.confocal {
        (k.sqrt(), k.sqrt())
    } else {
        (
            (k * (g.g2 / (g.g1 * g.q)).sqrt()).sqrt(),
            (k * (g.g1 / (g.g2 * g.q)).sqrt()).sqrt(),
        )
    };
    let ctx = Ctx {
        x: xf,
        u,
        positive: [true, false, false, true],
        names: NAMES4,
        r: rr.as_ref(),
        full,
    };
    Ok(SpotFields {
        spot_1: pf(&g, &u, ctx.one(v1, s1)),
        spot_2: pf(&g, &u, ctx.one(v2, s2)),
    })
}

fn map_waist<T: Float>(r: CavityWaistFields<PropagatedField<T, 4>>) -> CavityWaistFields<Field<T>> {
    CavityWaistFields {
        radius: field(r.radius),
        position: field(r.position),
    }
}

fn map_spots<T: Float>(r: SpotFields<PropagatedField<T, 4>>) -> SpotFields<Field<T>> {
    SpotFields {
        spot_1: field(r.spot_1),
        spot_2: field(r.spot_2),
    }
}

/// The Gouy phase of one pass of a cavity, with measured inputs.
/// Use it when the length or a curvature has an uncertainty.
///
/// Same inputs, in the same order, as [`gouy_phase_one_pass`]; each is a [`Measured`]. The value
/// is the plain result. Near the confocal point the result is an error that says the slope
/// depends on the direction. A `near_limit` warning shows a point near the edge of stability.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::Unavailable`] at or near the confocal point.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::gouy_phase_one_pass_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let l = Measured::new(1.0_f64, 0.01).unwrap();
/// let r = gouy_phase_one_pass_u(l, e(0.5), e(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`gouy_phase_one_pass`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `gouy_phase_one_pass`.
/// Source not complete yet: same as `gouy_phase_one_pass`, which is in this list.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn gouy_phase_one_pass_u<T: Float>(
    length: Measured<T>,
    curvature_1: Measured<T>,
    curvature_2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split([length, curvature_1, curvature_2]);
    gouy_core(x, s, None, false).map(|p| p.output)
}

/// The Gouy phase of one pass with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`gouy_phase_one_pass_u`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`gouy_phase_one_pass_u`]; [`UncertainError::BadCorrelation`] for a bad matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::gouy_phase_one_pass_propagate;
/// let p = gouy_phase_one_pass_propagate([1.0_f64, 0.5, 0.5], [0.0; 3], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
/// [`gouy_phase_one_pass`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `gouy_phase_one_pass`.
/// Source not complete yet: same as `gouy_phase_one_pass`, which is in this list.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn gouy_phase_one_pass_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    gouy_core(values, std_devs, correlation.as_ref(), true)
}

/// The waist of a two-mirror cavity, with measured inputs.
/// Use it when a length, a curvature or the wavelength has an uncertainty.
///
/// Same inputs, in the same order, as [`cavity_waist`]; each is a [`Measured`]. Each field is
/// the plain result; a field is unavailable with a reason at or near the confocal point.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::cavity_waist_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let l = Measured::new(1.0_f64, 0.001).unwrap();
/// let w = cavity_waist_u(l, e(0.5), e(0.5), e(1e-6)).unwrap();
/// assert!(w.radius.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`cavity_waist`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `cavity_waist`.
/// Source not complete yet: same as `cavity_waist`, which is in this list.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn cavity_waist_u<T: Float>(
    length: Measured<T>,
    curvature_1: Measured<T>,
    curvature_2: Measured<T>,
    wavelength: Measured<T>,
) -> Result<CavityWaistFields<Field<T>>, UncertainError> {
    let (x, s) = split([length, curvature_1, curvature_2, wavelength]);
    waist_core(x, s, None, false).map(map_waist)
}

/// The cavity waist with the full gradient of each output: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`cavity_waist_u`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`cavity_waist_u`]; [`UncertainError::BadCorrelation`] for a bad matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::cavity_waist_propagate;
/// let r = cavity_waist_propagate([1.0_f64, 0.25, 0.25, 1e-6], [0.0; 4], None).unwrap();
/// assert!(r.radius.unwrap().output.value > 0.0);
/// ```
///
/// # See also
/// [`cavity_waist`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `cavity_waist`.
/// Source not complete yet: same as `cavity_waist`, which is in this list.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn cavity_waist_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<CavityWaistFields<PropagatedField<T, 4>>, UncertainError> {
    waist_core(values, std_devs, correlation.as_ref(), true)
}

/// The spot radii on the two mirrors of a cavity, with measured inputs.
/// Use it when a length, a curvature or the wavelength has an uncertainty.
///
/// Same inputs, in the same order, as [`mirror_spot_radii`]; each is a [`Measured`]. Each field
/// is the plain result; a field is unavailable with a reason at or near the confocal point.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::mirror_spot_radii_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let l = Measured::new(1.0_f64, 0.001).unwrap();
/// let w = mirror_spot_radii_u(l, e(0.5), e(0.5), e(1e-6)).unwrap();
/// assert!(w.spot_1.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`mirror_spot_radii`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `mirror_spot_radii`.
/// Source not complete yet: same as `mirror_spot_radii`, which is in this list.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn mirror_spot_radii_u<T: Float>(
    length: Measured<T>,
    curvature_1: Measured<T>,
    curvature_2: Measured<T>,
    wavelength: Measured<T>,
) -> Result<SpotFields<Field<T>>, UncertainError> {
    let (x, s) = split([length, curvature_1, curvature_2, wavelength]);
    spots_core(x, s, None, false).map(map_spots)
}

/// The spot radii with the full gradient of each output: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`mirror_spot_radii_u`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`mirror_spot_radii_u`]; [`UncertainError::BadCorrelation`] for a bad matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::mirror_spot_radii_propagate;
/// let r = mirror_spot_radii_propagate([1.0_f64, 0.25, 0.25, 1e-6], [0.0; 4], None).unwrap();
/// assert!(r.spot_1.unwrap().output.value > 0.0);
/// ```
///
/// # See also
/// [`mirror_spot_radii`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `mirror_spot_radii`.
/// Source not complete yet: same as `mirror_spot_radii`, which is in this list.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn mirror_spot_radii_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<SpotFields<PropagatedField<T, 4>>, UncertainError> {
    spots_core(values, std_devs, correlation.as_ref(), true)
}
