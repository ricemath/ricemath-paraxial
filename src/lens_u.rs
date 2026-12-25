//! Numbers with an uncertainty for the functions of `lens` (`_u` and `_propagate` forms).
//!
//! The plain functions do not change. The derivatives are exact; the value is the result of the
//! plain function, bit for bit. These items are re-exported from `crate::lens`.

use crate::error::Error;
use crate::float::Float;
use crate::lens::{
    abbe_number, achromat_powers, axial_colour, partial_dispersion, secondary_spectrum,
    thick_lens_focal_length, thick_lens_matrix, thin_lens_image,
};
use crate::uncertain::{Field, Measured, Propagated, PropagatedMany, Uncertain, UncertainError};
use crate::uncertain_many::{Spec, run_many, single, split_measured};

fn one<T: Float>(r: Result<T, Error>) -> Result<[T; 1], Error> {
    r.map(|v| [v])
}

/// The power of a thick lens and its gradient, for inputs `[c1, c2, t, n, n0]`.
fn power(v: [f64; 5]) -> (f64, [f64; 5]) {
    let [c1, c2, t, n, nm] = v;
    let (p1, p2) = ((n - nm) * c1, (nm - n) * c2);
    let p = (p1 + p2) - t * p1 * p2 / n;
    let grad = [
        (n - nm) * (1.0 - t * p2 / n),
        (nm - n) * (1.0 - t * p1 / n),
        -p1 * p2 / n,
        c1 - c2 - (t * p2 / n) * c1 + (t * p1 / n) * c2 + t * p1 * p2 / (n * n),
        -c1 + c2 + (t * p2 / n) * c1 - (t * p1 / n) * c2,
    ];
    (p, grad)
}

fn thick_lens_matrix_core<T: Float>(
    x: [T; 5],
    s: [T; 5],
    r: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<PropagatedMany<T, 5, 4>, UncertainError> {
    let spec = Spec {
        names: [
            "curvature_1",
            "curvature_2",
            "thickness",
            "lens_index",
            "medium_index",
        ],
        positive: [false, false, true, true, true],
        edge: [0.0; 5],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| {
            let [c1, c2, t, n, nm] = v;
            let (p1, p2) = ((n - nm) * c1, (nm - n) * c2);
            let (p, dp) = power(v);
            let [d0, d1, d2, d3, d4] = dp;
            let a = [
                -t * (n - nm) / n,
                0.0,
                -p1 / n,
                -t * c1 / n + t * p1 / (n * n),
                t * c1 / n,
            ];
            let b = [0.0, 0.0, nm / n, -t * nm / (n * n), t / n];
            let c = [
                -d0 / nm,
                -d1 / nm,
                -d2 / nm,
                -d3 / nm,
                -d4 / nm + p / (nm * nm),
            ];
            let d = [
                0.0,
                -t * (nm - n) / n,
                -p2 / n,
                t * c2 / n + t * p2 / (n * n),
                -t * c2 / n,
            ];
            [a, b, c, d]
        },
        thick_lens_matrix(x[0], x[1], x[2], x[3], x[4]).map(|m| [m.a, m.b, m.c, m.d]),
        x,
        s,
        r,
        full,
    )
}

/// The matrix of a thick lens, with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`thick_lens_matrix`]. The result is `[a, b, c, d]`, each a [`Field`] with the bits of the plain value. A `near_limit` warning names `thickness` or an index within 2 standard deviations of 0. The value is the plain result, bit for bit.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::thick_lens_matrix_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let t = Measured::new(0.005_f64, 1e-4).unwrap();
/// let [a, b, c, d] = thick_lens_matrix_u(
///     Measured::exact(0.02),
///     Measured::exact(-0.02),
///     t,
///     Measured::exact(1.5),
///     Measured::exact(1.0),
/// )
/// .unwrap();
/// assert!(a.unwrap().std_dev > 0.0 && b.unwrap().std_dev > 0.0);
/// assert!(c.is_ok() && d.is_ok());
/// ```
///
/// # See also
/// [`thick_lens_matrix`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `thick_lens_matrix`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn thick_lens_matrix_u<T: Float>(
    curvature_1: Measured<T>,
    curvature_2: Measured<T>,
    thickness: Measured<T>,
    lens_index: Measured<T>,
    medium_index: Measured<T>,
) -> Result<[Field<T>; 4], UncertainError> {
    let (x, s) = split_measured([
        curvature_1,
        curvature_2,
        thickness,
        lens_index,
        medium_index,
    ]);
    thick_lens_matrix_core(x, s, None, false).map(|p| p.outputs)
}

/// The matrix of a thick lens, with measured inputs with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`thick_lens_matrix`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`thick_lens_matrix_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::thick_lens_matrix_propagate;
/// let p = thick_lens_matrix_propagate([0.02_f64, -0.02, 0.005, 1.5, 1.0], [0.0; 5], None).unwrap();
/// assert!((p.gradient[1][2] - 1.0 / 1.5).abs() < 1e-12);
/// ```
///
/// # See also
/// [`thick_lens_matrix`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `thick_lens_matrix`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn thick_lens_matrix_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<PropagatedMany<T, 5, 4>, UncertainError> {
    thick_lens_matrix_core(values, std_devs, correlation.as_ref(), true)
}

fn thick_lens_focal_length_core<T: Float>(
    x: [T; 5],
    s: [T; 5],
    r: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<PropagatedMany<T, 5, 1>, UncertainError> {
    let spec = Spec {
        names: [
            "curvature_1",
            "curvature_2",
            "thickness",
            "lens_index",
            "medium_index",
        ],
        positive: [false, false, true, true, true],
        edge: [0.0; 5],
        pole: Some(power),
    };
    run_many(
        &spec,
        |v, o| {
            let (p, dp) = power(v);
            let [d0, d1, d2, d3, d4] = dp;
            let (nm, f) = (v[4], o[0]);
            let q = p * p;
            [[
                -nm * d0 / q,
                -nm * d1 / q,
                -nm * d2 / q,
                -nm * d3 / q,
                f / nm - nm * d4 / q,
            ]]
        },
        one(thick_lens_focal_length(x[0], x[1], x[2], x[3], x[4])),
        x,
        s,
        r,
        full,
    )
}

/// The focal length of a thick lens, with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`thick_lens_focal_length`]. The standard deviation is a length. A `near_limit` warning names `thickness` or an index within 2 standard deviations of 0. When the lens power is within 2 standard deviations of 0 (an afocal lens, a pole) the focal length is unavailable and the call gives [`UncertainError::Unavailable`]. The value is the plain result, bit for bit.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::thick_lens_focal_length_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let t = Measured::new(0.005_f64, 1e-4).unwrap();
/// let f = thick_lens_focal_length_u(
///     Measured::exact(0.02),
///     Measured::exact(-0.02),
///     t,
///     Measured::exact(1.5),
///     Measured::exact(1.0),
/// )
/// .unwrap();
/// assert!(f.std_dev > 0.0);
/// ```
///
/// # See also
/// [`thick_lens_focal_length`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `thick_lens_focal_length`.
///
/// # Further reading
///
/// [Focal length](https://en.wikipedia.org/wiki/Focal_length) on English Wikipedia.
pub fn thick_lens_focal_length_u<T: Float>(
    curvature_1: Measured<T>,
    curvature_2: Measured<T>,
    thickness: Measured<T>,
    lens_index: Measured<T>,
    medium_index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([
        curvature_1,
        curvature_2,
        thickness,
        lens_index,
        medium_index,
    ]);
    thick_lens_focal_length_core(x, s, None, false)
        .and_then(single)
        .map(|p| p.output)
}

/// The focal length of a thick lens, with measured inputs with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`thick_lens_focal_length`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`thick_lens_focal_length_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::thick_lens_focal_length_propagate;
/// let p = thick_lens_focal_length_propagate([0.02_f64, -0.02, 0.005, 1.5, 1.0], [0.0; 5], None)
///     .unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # See also
/// [`thick_lens_focal_length`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `thick_lens_focal_length`.
///
/// # Further reading
///
/// [Focal length](https://en.wikipedia.org/wiki/Focal_length) on English Wikipedia.
pub fn thick_lens_focal_length_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    thick_lens_focal_length_core(values, std_devs, correlation.as_ref(), true).and_then(single)
}

fn thin_lens_image_core<T: Float>(
    x: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    full: bool,
) -> Result<PropagatedMany<T, 2, 2>, UncertainError> {
    let spec = Spec {
        names: ["focal_length", "object_distance"],
        positive: [false, false],
        edge: [0.0; 2],
        pole: Some(|v| (v[1] - v[0], [-1.0, 1.0])),
    };
    run_many(
        &spec,
        |v, _| {
            let [f, s] = v;
            let q = (s - f) * (s - f);
            [[s * s / q, -f * f / q], [-s / q, f / q]]
        },
        thin_lens_image(x[0], x[1]).map(|i| [i.distance, i.magnification]),
        x,
        s,
        r,
        full,
    )
}

/// The image of a thin lens, with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`thin_lens_image`]. The result is `[distance, magnification]`, each a [`Field`] with the bits of the plain value. The formula changes form at `abs(s) = abs(f)` with no change of value or slope, so there is no seam. When the object is within 2 standard deviations of the focal point (a pole) both outputs are unavailable and the call gives [`UncertainError::Unavailable`]. The value is the plain result, bit for bit.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::thin_lens_image_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let s = Measured::new(0.3_f64, 0.001).unwrap();
/// let [distance, magnification] = thin_lens_image_u(Measured::exact(0.1), s).unwrap();
/// assert!(distance.unwrap().std_dev > 0.0 && magnification.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`thin_lens_image`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `thin_lens_image`.
///
/// # Further reading
///
/// [Thin lens](https://en.wikipedia.org/wiki/Thin_lens) on English Wikipedia.
pub fn thin_lens_image_u<T: Float>(
    focal_length: Measured<T>,
    object_distance: Measured<T>,
) -> Result<[Field<T>; 2], UncertainError> {
    let (x, s) = split_measured([focal_length, object_distance]);
    thin_lens_image_core(x, s, None, false).map(|p| p.outputs)
}

/// The image of a thin lens, with measured inputs with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`thin_lens_image`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`thin_lens_image_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::thin_lens_image_propagate;
/// let p = thin_lens_image_propagate([0.1_f64, 0.3], [0.0; 2], None).unwrap();
/// assert!((p.gradient[0][1] + 0.25).abs() < 1e-12);
/// ```
///
/// # See also
/// [`thin_lens_image`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `thin_lens_image`.
///
/// # Further reading
///
/// [Thin lens](https://en.wikipedia.org/wiki/Thin_lens) on English Wikipedia.
pub fn thin_lens_image_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<PropagatedMany<T, 2, 2>, UncertainError> {
    thin_lens_image_core(values, std_devs, correlation.as_ref(), true)
}

fn abbe_number_core<T: Float>(
    x: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<PropagatedMany<T, 3, 1>, UncertainError> {
    let spec = Spec {
        names: ["index_d", "index_f", "index_c"],
        positive: [true, true, true],
        edge: [0.0; 3],
        pole: Some(|v| (v[1] - v[2], [0.0, 1.0, -1.0])),
    };
    run_many(
        &spec,
        |v, o| {
            let d = v[1] - v[2];
            [[1.0 / d, -o[0] / d, o[0] / d]]
        },
        one(abbe_number(x[0], x[1], x[2])),
        x,
        s,
        r,
        full,
    )
}

/// The Abbe number of a glass, with measured indices.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`abbe_number`]. A `near_limit` warning names an index within 2 standard deviations of 0. When `index_f - index_c` is within 2 standard deviations of 0 (a pole) the result is unavailable and the call gives [`UncertainError::Unavailable`]. The value is the plain result, bit for bit.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::abbe_number_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let nd = Measured::new(1.5168_f64, 1e-4).unwrap();
/// let v = abbe_number_u(nd, Measured::exact(1.5224), Measured::exact(1.5143)).unwrap();
/// assert!(v.std_dev > 0.0);
/// ```
///
/// # See also
/// [`abbe_number`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `abbe_number`.
///
/// # Further reading
///
/// [Abbe number](https://en.wikipedia.org/wiki/Abbe_number) on English Wikipedia.
pub fn abbe_number_u<T: Float>(
    index_d: Measured<T>,
    index_f: Measured<T>,
    index_c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([index_d, index_f, index_c]);
    abbe_number_core(x, s, None, false)
        .and_then(single)
        .map(|p| p.output)
}

/// The Abbe number of a glass, with measured indices with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`abbe_number`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`abbe_number_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::abbe_number_propagate;
/// let p = abbe_number_propagate([1.5168_f64, 1.5224, 1.5143], [0.0; 3], None).unwrap();
/// assert!((p.gradient[0] - 1.0 / (1.5224 - 1.5143)).abs() < 1e-9);
/// ```
///
/// # See also
/// [`abbe_number`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `abbe_number`.
///
/// # Further reading
///
/// [Abbe number](https://en.wikipedia.org/wiki/Abbe_number) on English Wikipedia.
pub fn abbe_number_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    abbe_number_core(values, std_devs, correlation.as_ref(), true).and_then(single)
}

fn partial_dispersion_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<PropagatedMany<T, 4, 1>, UncertainError> {
    let spec = Spec {
        names: ["index_short", "index_long", "index_f", "index_c"],
        positive: [true, true, true, true],
        edge: [0.0; 4],
        pole: Some(|v| (v[2] - v[3], [0.0, 0.0, 1.0, -1.0])),
    };
    run_many(
        &spec,
        |v, o| {
            let d = v[2] - v[3];
            [[1.0 / d, -1.0 / d, -o[0] / d, o[0] / d]]
        },
        one(partial_dispersion(x[0], x[1], x[2], x[3])),
        x,
        s,
        r,
        full,
    )
}

/// The partial dispersion of a glass, with measured indices.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`partial_dispersion`]. A `near_limit` warning names an index within 2 standard deviations of 0. When `index_f - index_c` is within 2 standard deviations of 0 (a pole) the result is unavailable and the call gives [`UncertainError::Unavailable`]. The value is the plain result, bit for bit.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::partial_dispersion_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let ns = Measured::new(1.5190_f64, 1e-4).unwrap();
/// let p = partial_dispersion_u(
///     ns,
///     Measured::exact(1.5168),
///     Measured::exact(1.5224),
///     Measured::exact(1.5143),
/// )
/// .unwrap();
/// assert!(p.std_dev > 0.0);
/// ```
///
/// # See also
/// [`partial_dispersion`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `partial_dispersion`.
///
/// # Further reading
///
/// [Dispersion (optics)](https://en.wikipedia.org/wiki/Dispersion_(optics)) on English Wikipedia.
pub fn partial_dispersion_u<T: Float>(
    index_short: Measured<T>,
    index_long: Measured<T>,
    index_f: Measured<T>,
    index_c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([index_short, index_long, index_f, index_c]);
    partial_dispersion_core(x, s, None, false)
        .and_then(single)
        .map(|p| p.output)
}

/// The partial dispersion of a glass, with measured indices with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`partial_dispersion`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`partial_dispersion_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::partial_dispersion_propagate;
/// let p = partial_dispersion_propagate([1.519_f64, 1.5168, 1.5224, 1.5143], [0.0; 4], None)
///     .unwrap();
/// assert!((p.gradient[0] + p.gradient[1]).abs() < 1e-12);
/// ```
///
/// # See also
/// [`partial_dispersion`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `partial_dispersion`.
///
/// # Further reading
///
/// [Dispersion (optics)](https://en.wikipedia.org/wiki/Dispersion_(optics)) on English Wikipedia.
pub fn partial_dispersion_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    partial_dispersion_core(values, std_devs, correlation.as_ref(), true).and_then(single)
}

fn axial_colour_core<T: Float>(
    x: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    full: bool,
) -> Result<PropagatedMany<T, 2, 1>, UncertainError> {
    let spec = Spec {
        names: ["focal_length", "abbe"],
        positive: [false, false],
        edge: [0.0; 2],
        pole: Some(|v| (v[1], [0.0, 1.0])),
    };
    run_many(
        &spec,
        |v, o| [[1.0 / v[1], -o[0] / v[1]]],
        one(axial_colour(x[0], x[1])),
        x,
        s,
        r,
        full,
    )
}

/// The axial colour of a lens, with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`axial_colour`]. The standard deviation is a length. When `abbe` is within 2 standard deviations of 0 (a pole) the result is unavailable and the call gives [`UncertainError::Unavailable`]. The value is the plain result, bit for bit.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::axial_colour_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let f = Measured::new(0.1_f64, 1e-3).unwrap();
/// let c = axial_colour_u(f, Measured::exact(64.0)).unwrap();
/// assert!((c.std_dev - 1e-3 / 64.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`axial_colour`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `axial_colour`.
///
/// # Further reading
///
/// [Chromatic aberration](https://en.wikipedia.org/wiki/Chromatic_aberration) on English Wikipedia.
pub fn axial_colour_u<T: Float>(
    focal_length: Measured<T>,
    abbe: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([focal_length, abbe]);
    axial_colour_core(x, s, None, false)
        .and_then(single)
        .map(|p| p.output)
}

/// The axial colour of a lens, with measured inputs with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`axial_colour`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`axial_colour_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::axial_colour_propagate;
/// let p = axial_colour_propagate([0.1_f64, 64.0], [0.0; 2], None).unwrap();
/// assert!((p.gradient[0] - 1.0 / 64.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`axial_colour`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `axial_colour`.
///
/// # Further reading
///
/// [Chromatic aberration](https://en.wikipedia.org/wiki/Chromatic_aberration) on English Wikipedia.
pub fn axial_colour_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    axial_colour_core(values, std_devs, correlation.as_ref(), true).and_then(single)
}

fn achromat_powers_core<T: Float>(
    x: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<PropagatedMany<T, 3, 2>, UncertainError> {
    let spec = Spec {
        names: ["power", "abbe_1", "abbe_2"],
        positive: [false, false, false],
        edge: [0.0; 3],
        pole: Some(|v| (v[1] - v[2], [0.0, 1.0, -1.0])),
    };
    run_many(
        &spec,
        |v, _| {
            let [p, a1, a2] = v;
            let d = a1 - a2;
            [
                [a1 / d, -p * a2 / (d * d), p * a1 / (d * d)],
                [-a2 / d, p * a2 / (d * d), -p * a1 / (d * d)],
            ]
        },
        achromat_powers(x[0], x[1], x[2]).map(|(a, b)| [a, b]),
        x,
        s,
        r,
        full,
    )
}

/// The two powers of an achromatic pair, with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`achromat_powers`]. The result is `[power_1, power_2]`, each a [`Field`] with the bits of the plain value. When `abbe_1 - abbe_2` is within 2 standard deviations of 0 (a pole) both outputs are unavailable and the call gives [`UncertainError::Unavailable`]. The value is the plain result, bit for bit.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::achromat_powers_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let p = Measured::new(10.0_f64, 0.1).unwrap();
/// let [p1, p2] = achromat_powers_u(p, Measured::exact(64.0), Measured::exact(36.0)).unwrap();
/// assert!(p1.unwrap().std_dev > 0.0 && p2.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`achromat_powers`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `achromat_powers`.
///
/// # Further reading
///
/// [Achromatic lens](https://en.wikipedia.org/wiki/Achromatic_lens) on English Wikipedia.
pub fn achromat_powers_u<T: Float>(
    power: Measured<T>,
    abbe_1: Measured<T>,
    abbe_2: Measured<T>,
) -> Result<[Field<T>; 2], UncertainError> {
    let (x, s) = split_measured([power, abbe_1, abbe_2]);
    achromat_powers_core(x, s, None, false).map(|p| p.outputs)
}

/// The two powers of an achromatic pair, with measured inputs with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`achromat_powers`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`achromat_powers_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::achromat_powers_propagate;
/// let p = achromat_powers_propagate([10.0_f64, 64.0, 36.0], [0.0; 3], None).unwrap();
/// assert!((p.gradient[0][0] + p.gradient[1][0] - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
/// [`achromat_powers`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `achromat_powers`.
///
/// # Further reading
///
/// [Achromatic lens](https://en.wikipedia.org/wiki/Achromatic_lens) on English Wikipedia.
pub fn achromat_powers_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<PropagatedMany<T, 3, 2>, UncertainError> {
    achromat_powers_core(values, std_devs, correlation.as_ref(), true)
}

fn secondary_spectrum_core<T: Float>(
    x: [T; 5],
    s: [T; 5],
    r: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<PropagatedMany<T, 5, 1>, UncertainError> {
    let spec = Spec {
        names: ["focal_length", "partial_1", "abbe_1", "partial_2", "abbe_2"],
        positive: [false; 5],
        edge: [0.0; 5],
        pole: Some(|v| (v[2] - v[4], [0.0, 0.0, 1.0, 0.0, -1.0])),
    };
    run_many(
        &spec,
        |v, o| {
            let [f, p1, a1, p2, a2] = v;
            let q = a1 - a2;
            [[(p1 - p2) / q, f / q, -o[0] / q, -f / q, o[0] / q]]
        },
        one(secondary_spectrum(x[0], x[1], x[2], x[3], x[4])),
        x,
        s,
        r,
        full,
    )
}

/// The result of [`secondary_spectrum`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`secondary_spectrum`]; each real input is one [`Measured`]. This is the secondary spectrum of a doublet. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::secondary_spectrum_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = secondary_spectrum_u(Measured::new(0.1_f64, 1e-3).unwrap(), Measured::exact(0.54), Measured::exact(64.0), Measured::exact(0.56), Measured::exact(36.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`secondary_spectrum`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `secondary_spectrum`.
///
/// # Further reading
///
/// [Dispersion (optics)](https://en.wikipedia.org/wiki/Dispersion_(optics)) on English Wikipedia.
pub fn secondary_spectrum_u<T: Float>(
    focal_length: Measured<T>,
    partial_1: Measured<T>,
    abbe_1: Measured<T>,
    partial_2: Measured<T>,
    abbe_2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([focal_length, partial_1, abbe_1, partial_2, abbe_2]);
    secondary_spectrum_core(x, s, None, false)
        .and_then(single)
        .map(|p| p.output)
}

/// The result of [`secondary_spectrum`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`secondary_spectrum`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`secondary_spectrum_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::lens::secondary_spectrum_propagate;
/// let p = secondary_spectrum_propagate([0.1_f64, 0.54, 64.0, 0.56, 36.0], [0.0; 5], None).unwrap();
/// assert!((p.gradient[1] - 0.1 / 28.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`secondary_spectrum`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `secondary_spectrum`.
///
/// # Further reading
///
/// [Dispersion (optics)](https://en.wikipedia.org/wiki/Dispersion_(optics)) on English Wikipedia.
pub fn secondary_spectrum_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    secondary_spectrum_core(values, std_devs, correlation.as_ref(), true).and_then(single)
}
