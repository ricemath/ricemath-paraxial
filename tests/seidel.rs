//! Seidel surface fixture replays (routes O and X) and optical properties (route P).

#[cfg(test)]
mod common;

use ricemath_paraxial::matrix::{curved_interface, trace_ray};
use ricemath_paraxial::seidel::surface_seidel;
use ricemath_paraxial::{Error, Float, Ray, SeidelSums};

fn values<T>(s: SeidelSums<T>) -> [T; 5] {
    [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]
}

fn replay<T: Float>() {
    let r = common::replay::<T, _>("surface_seidel", |v, a| {
        surface_seidel(
            a[0],
            a[1],
            a[2],
            common::ray(&a[3..5]),
            common::ray(&a[5..7]),
        )
        .map(|s| {
            common::field(
                v,
                &[
                    ("spherical", s.spherical),
                    ("coma", s.coma),
                    ("astigmatism", s.astigmatism),
                    ("petzval", s.petzval),
                    ("distortion", s.distortion),
                ],
            )
        })
    });
    assert_eq!((r.rows, r.error_rows), (184, 9));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

#[test]
fn equal_indices_give_zero_sums() {
    for c in [-4.0_f64, 0.0, 2.0] {
        let s = surface_seidel(c, 1.5, 1.5, Ray::new(0.02, -0.03), Ray::new(0.01, 0.04)).unwrap();
        for v in values(s) {
            assert!(common::close(v, 0.0, 0.0));
        }
    }
}

#[test]
fn flat_surface_has_zero_petzval() {
    let s = surface_seidel(
        0.0_f64,
        1.0,
        1.5,
        Ray::new(0.02, -0.03),
        Ray::new(0.01, 0.04),
    )
    .unwrap();
    assert!(common::close(s.petzval, 0.0, 0.0));
}

#[test]
fn chief_through_centre_gives_zero_coma_astigmatism_distortion() {
    for c in [-4.0_f64, 0.0, 2.0] {
        let chief = Ray::new(0.015, -0.015 * c);
        let s = surface_seidel(c, 1.0, 1.5, Ray::new(0.02, -0.03), chief).unwrap();
        for v in [s.coma, s.astigmatism, s.distortion] {
            assert!(common::close(v, 0.0, 0.0));
        }
    }
}

#[test]
fn stop_shift_relations() {
    let marginal = Ray::new(0.02_f64, -0.03);
    let chief = Ray::new(0.01, 0.04);
    for c in [-4.0, 0.0, 2.0] {
        let s = surface_seidel(c, 1.0, 1.5, marginal, chief).unwrap();
        let e = (chief.height * c + chief.slope) / (marginal.height * c + marginal.slope);
        for (v, expected) in [
            (s.coma, e * s.spherical),
            (s.astigmatism, e * e * s.spherical),
        ] {
            assert!(common::within((v - expected).abs(), 1e-13 * expected.abs()));
        }
    }
}

#[test]
fn thin_lens_sums_are_finite_and_petzval_matches() {
    let marginal = Ray::new(0.02_f64, -0.03);
    let chief = Ray::new(0.01, 0.04);
    let n = 1.5;
    for (c1, c2) in [(2.0, -3.0), (-2.0, 3.0), (0.0, -4.0)] {
        let first = surface_seidel(c1, 1.0, n, marginal, chief).unwrap();
        let m = curved_interface(c1, 1.0, n).unwrap();
        let marginal2 = trace_ray(m, marginal).unwrap();
        let chief2 = trace_ray(m, chief).unwrap();
        let second = surface_seidel(c2, n, 1.0, marginal2, chief2).unwrap();
        for (a, b) in values(first).into_iter().zip(values(second)) {
            assert!((a + b).is_finite());
        }
        let lag = marginal.height * (chief.height * c1 + chief.slope)
            - chief.height * (marginal.height * c1 + marginal.slope);
        let lag2 = n
            * (marginal2.height * (chief2.height * c2 + chief2.slope)
                - chief2.height * (marginal2.height * c2 + marginal2.slope));
        assert!(common::within((lag2 - lag).abs(), 1e-13 * lag.abs()));
        let expected = lag * lag * (n - 1.0) * (c1 - c2) / n;
        assert!(common::within(
            (first.petzval + second.petzval - expected).abs(),
            1e-13 * expected.abs()
        ));
    }
}

#[test]
fn f32_agrees_with_f64() {
    let s64 = surface_seidel(
        2.0_f64,
        1.0,
        1.5,
        Ray::new(0.02, -0.03),
        Ray::new(0.01, 0.04),
    )
    .unwrap();
    let s32 = surface_seidel(
        2.0_f32,
        1.0,
        1.5,
        Ray::new(0.02, -0.03),
        Ray::new(0.01, 0.04),
    )
    .unwrap();
    for (a, b) in values(s32).into_iter().zip(values(s64)) {
        assert!(common::within((f64::from(a) - b).abs(), 1e-5 * b.abs()));
    }
}

#[test]
fn marginal_through_centre_keeps_distortion_finite() {
    let s = surface_seidel(
        2.0_f64,
        1.0,
        1.5,
        Ray::new(0.02, -0.04),
        Ray::new(0.01, 0.04),
    )
    .unwrap();
    assert!(s.distortion.is_finite() && s.distortion.abs() > 0.0);
    assert!(common::close(s.spherical, 0.0, 0.0));
}

#[test]
fn invalid_inputs_are_checked_in_argument_order() {
    let ray = Ray::new(0.02_f64, -0.03);
    let bad = Ray::new(f64::NAN, f64::INFINITY);
    for (c, n1, n2, marginal, chief, name) in [
        (f64::NAN, 0.0, 0.0, bad, bad, "curvature"),
        (2.0, 0.0, 0.0, bad, bad, "index_before"),
        (2.0, 1.0, 0.0, bad, bad, "index_after"),
        (2.0, 1.0, 1.5, bad, bad, "marginal"),
        (2.0, 1.0, 1.5, ray, bad, "chief"),
    ] {
        assert!(matches!(surface_seidel(c, n1, n2, marginal, chief),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name));
    }
    assert!(matches!(
        surface_seidel(f64::MAX, 1.0, 1.5, ray, ray),
        Err(Error::NoValue { .. })
    ));
}
