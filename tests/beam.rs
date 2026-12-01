//! Tests of the q law and of the waist after a system: fixture replay (routes O and X) and
//! the route P properties.

#[cfg(test)]
mod common;

use ricemath_paraxial::beam::{transform_q, waist_after_system};
use ricemath_paraxial::matrix::{compose, propagation, thin_lens};
use ricemath_paraxial::{Complex, Error, Float, RayMatrix, Waist};

fn counts(r: &common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let transform = counts(&common::replay::<T, _>("transform_q", |v, a| {
        transform_q(common::matrix(&a[0..4]), common::complex(&a[4..6]))
            .map(|z| common::field(v, &[("re", z.re), ("im", z.im)]))
    }));
    let after = counts(&common::replay::<T, _>("waist_after_system", |v, a| {
        waist_after_system(
            common::matrix(&a[0..4]),
            common::waist(&a[4..6]),
            a[6],
            a[7],
            a[8],
        )
        .map(|w| common::field(v, &[("radius", w.radius), ("position", w.position)]))
    }));
    [transform, after]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(85, 7), (57, 13)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(85, 7), (57, 13)]);
}

/// `|got - want| <= tol * scale` (a route P bound; not an exact compare).
fn bounded(got: f64, want: f64, scale: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * scale
}

fn identity_keeps_q_of<T: Float>() {
    let q = Complex::new(T::from_f64(-1.25), T::from_f64(0.5));
    let out = transform_q(RayMatrix::identity(), q).unwrap();
    assert!(common::close(out.re, q.re, 0.0));
    assert!(common::close(out.im, q.im, 0.0));
}

/// Route P: the identity matrix keeps `q` exactly.
#[test]
fn identity_keeps_q() {
    identity_keeps_q_of::<f64>();
    identity_keeps_q_of::<f32>();
}

fn propagation_adds_distance_of<T: Float>() {
    let q = Complex::new(T::from_f64(0.25), T::from_f64(0.5));
    for distance in [T::from_f64(0.75), T::from_f64(-0.5)] {
        let out = transform_q(propagation(distance).unwrap(), q).unwrap();
        assert!(common::close(out.re, q.re + distance, 0.0));
        assert!(common::close(out.im, q.im, 0.0));
    }
}

/// Route P: free propagation of length `d` adds `d` to the real part and keeps the imaginary
/// part.
#[test]
fn propagation_adds_distance() {
    propagation_adds_distance_of::<f64>();
    propagation_adds_distance_of::<f32>();
}

/// Route P: the q law of a lens followed by a propagation equals the two transforms in that
/// order, within a relative `1e-13` of `|q|`.
#[test]
fn transform_of_a_product_is_two_transforms() {
    let cases = [
        (0.5_f64, 0.2_f64, 0.3_f64, 1.2_f64),
        (-0.4, 2.0, -1.0, 0.25),
        (1.5, -3.0, 0.0, 4.0),
        (0.1, 0.1, 10.0, 0.01),
    ];
    for (distance, focal, re, im) in cases {
        let q = Complex::new(re, im);
        let lens = thin_lens(focal).unwrap();
        let space = propagation(distance).unwrap();
        let together = transform_q(compose(space, lens).unwrap(), q).unwrap();
        let stepwise = transform_q(space, transform_q(lens, q).unwrap()).unwrap();
        let scale = re.hypot(im);
        assert!(
            bounded(together.re, stepwise.re, scale, 1e-13),
            "re distance={distance} focal={focal}"
        );
        assert!(
            bounded(together.im, stepwise.im, scale, 1e-13),
            "im distance={distance} focal={focal}"
        );
    }
}

/// Route P: a thin lens of focal length `f` at a waist with `zR = f` puts the new waist at
/// `f / 2` with radius `w0 / sqrt(2)`, within a relative `1e-13`.
#[test]
fn thin_lens_at_a_matched_waist() {
    for (focal, w0) in [(1.0_f64, 1.0_f64), (2.0, 0.5), (0.25, 0.8)] {
        let wavelength = core::f64::consts::PI * w0 * w0 / focal;
        let out = waist_after_system(
            thin_lens(focal).unwrap(),
            Waist::new(w0, 0.0),
            wavelength,
            1.0,
            1.0,
        )
        .unwrap();
        let want_position = focal / 2.0;
        let want_radius = w0 / 2.0_f64.sqrt();
        assert!(
            bounded(out.position, want_position, want_position.abs(), 1e-13),
            "position focal={focal} w0={w0}"
        );
        assert!(
            bounded(out.radius, want_radius, want_radius.abs(), 1e-13),
            "radius focal={focal} w0={w0}"
        );
    }
}

fn rejects_non_positive_imaginary_part<T: Float>() {
    let m = RayMatrix::<T>::identity();
    for im in [T::ZERO, -T::ONE, -T::ZERO] {
        assert!(matches!(
            transform_q(m, Complex::new(T::ONE, im)),
            Err(Error::InvalidInput { name: "q", .. })
        ));
    }
}

fn negative_determinant_has_no_waist<T: Float>() {
    let m = RayMatrix::new(T::ONE, T::ZERO, T::ZERO, -T::ONE);
    assert!(matches!(
        waist_after_system(
            m,
            Waist::new(T::from_f64(1e-3), T::ZERO),
            T::from_f64(1e-6),
            T::ONE,
            T::ONE,
        ),
        Err(Error::NoValue { .. })
    ));
}

/// Route P: `q` with `im <= 0` is `InvalidInput` named `"q"`; a matrix with determinant `-1`
/// gives `NoValue` for the waist (the output `q` has no positive imaginary part).
#[test]
fn errors_name_q_and_reject_a_negative_determinant() {
    rejects_non_positive_imaginary_part::<f64>();
    rejects_non_positive_imaginary_part::<f32>();
    negative_determinant_has_no_waist::<f64>();
    negative_determinant_has_no_waist::<f32>();
}

/// Route P: `f32` agrees with `f64` within a relative `1e-5` at ordinary inputs.
#[test]
fn f32_agrees_with_f64() {
    let q64 = Complex::new(0.3_f64, 1.2);
    let q32 = Complex::new(0.3_f32, 1.2);
    let lens64 = transform_q(thin_lens(2.0_f64).unwrap(), q64).unwrap();
    let lens32 = transform_q(thin_lens(2.0_f32).unwrap(), q32).unwrap();
    assert!(bounded(
        lens32.re.to_f64(),
        lens64.re,
        lens64.re.abs(),
        1e-5
    ));
    assert!(bounded(
        lens32.im.to_f64(),
        lens64.im,
        lens64.im.abs(),
        1e-5
    ));

    let space64 = transform_q(propagation(0.4_f64).unwrap(), q64).unwrap();
    let space32 = transform_q(propagation(0.4_f32).unwrap(), q32).unwrap();
    assert!(bounded(
        space32.re.to_f64(),
        space64.re,
        space64.re.abs(),
        1e-5
    ));
    assert!(bounded(
        space32.im.to_f64(),
        space64.im,
        space64.im.abs(),
        1e-5
    ));

    let waist64 = waist_after_system(
        thin_lens(0.1_f64).unwrap(),
        Waist::new(1e-3, -0.02),
        1e-6,
        1.0,
        1.0,
    )
    .unwrap();
    let waist32 = waist_after_system(
        thin_lens(0.1_f32).unwrap(),
        Waist::new(1e-3, -0.02),
        1e-6,
        1.0,
        1.0,
    )
    .unwrap();
    assert!(bounded(
        waist32.radius.to_f64(),
        waist64.radius,
        waist64.radius.abs(),
        1e-5
    ));
    assert!(bounded(
        waist32.position.to_f64(),
        waist64.position,
        waist64.position.abs(),
        1e-5
    ));
}
