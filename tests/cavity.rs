//! Two-mirror cavity fixture replays (routes O and X) and resonator properties (route P).

#[cfg(test)]
mod common;

use ricemath_paraxial::cavity::{
    cavity_waist, g_parameter, gouy_phase_one_pass, mirror_spot_radii,
};
use ricemath_paraxial::{Error, Float};

fn replay<T: Float>() {
    let r = common::replay::<T, _>("g_parameter", |_, a| g_parameter(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (24, 6));
    let r = common::replay::<T, _>("cavity_waist", |v, a| {
        cavity_waist(a[0], a[1], a[2], a[3])
            .map(|w| common::field(v, &[("radius", w.radius), ("position", w.position)]))
    });
    assert_eq!((r.rows, r.error_rows), (67, 15));
    let r = common::replay::<T, _>("mirror_spot_radii", |v, a| {
        mirror_spot_radii(a[0], a[1], a[2], a[3])
            .map(|(w1, w2)| common::field(v, &[("mirror_1", w1), ("mirror_2", w2)]))
    });
    assert_eq!((r.rows, r.error_rows), (67, 15));
    let r = common::replay::<T, _>("gouy_phase_one_pass", |_, a| {
        gouy_phase_one_pass(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (23, 10));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn relative(actual: f64, expected: f64, tol: f64) -> bool {
    (actual - expected).abs() <= tol * expected.abs()
}

#[test]
fn symmetric_cavity_waist_is_centred_and_spots_match() {
    let length = 1.0_f64;
    let curvature = 0.3_f64;
    let wavelength = 1.0e-6_f64;
    let waist = cavity_waist(length, curvature, curvature, wavelength).unwrap();
    assert!(common::close(waist.position, 0.5, 4.0));
    let (spot_1, spot_2) = mirror_spot_radii(length, curvature, curvature, wavelength).unwrap();
    assert!(common::close(spot_1, spot_2, 4.0));
}

#[test]
fn confocal_limit_matches_closed_forms() {
    let length = 2.0_f64;
    let curvature = 0.5_f64;
    let wavelength = 1.0e-6_f64;
    let pi = std::f64::consts::PI;
    let waist = cavity_waist(length, curvature, curvature, wavelength).unwrap();
    let w0 = (wavelength * length / (2.0 * pi)).sqrt();
    let spot = (wavelength * length / pi).sqrt();
    let (spot_1, spot_2) = mirror_spot_radii(length, curvature, curvature, wavelength).unwrap();
    let phase = gouy_phase_one_pass(length, curvature, curvature).unwrap();
    assert!(relative(waist.radius, w0, 1e-14));
    assert!(relative(waist.position, length * 0.5, 1e-14));
    assert!(relative(spot_1, spot, 1e-14));
    assert!(relative(spot_2, spot, 1e-14));
    assert!(relative(phase, pi * 0.5, 1e-14));
}

#[test]
fn exchanging_mirrors_exchanges_spots_and_waist() {
    let length = 1.5_f64;
    let curvature_1 = 0.2_f64;
    let curvature_2 = 0.4_f64;
    let wavelength = 1.0e-6_f64;
    let here = cavity_waist(length, curvature_1, curvature_2, wavelength).unwrap();
    let swapped = cavity_waist(length, curvature_2, curvature_1, wavelength).unwrap();
    assert!((swapped.position - (length - here.position)).abs() <= 1e-13 * length);
    let (spot_1, spot_2) = mirror_spot_radii(length, curvature_1, curvature_2, wavelength).unwrap();
    let (other_1, other_2) =
        mirror_spot_radii(length, curvature_2, curvature_1, wavelength).unwrap();
    assert!(common::close(spot_1, other_2, 4.0));
    assert!(common::close(spot_2, other_1, 4.0));
}

fn assert_no_mode(length: f64, curvature_1: f64, curvature_2: f64) {
    let wavelength = 1.0e-6_f64;
    assert!(matches!(
        cavity_waist(length, curvature_1, curvature_2, wavelength),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        mirror_spot_radii(length, curvature_1, curvature_2, wavelength),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gouy_phase_one_pass(length, curvature_1, curvature_2),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn flat_concentric_and_negative_g_product_have_no_value() {
    assert_no_mode(1.0, 0.0, 0.0);
    // Concentric: each centre of curvature lies on the other mirror, c = 2 / L.
    assert_no_mode(1.0, 2.0, 2.0);
    // g1 = 1 - 3 = -2 and g2 = 1 - 0.2 = 0.8, so g1 g2 < 0.
    assert_no_mode(1.0, 3.0, 0.2);
}

#[test]
fn waist_is_no_larger_than_either_spot() {
    let wavelength = 1.0e-6_f64;
    let cases = [
        (1.0_f64, 0.3, 0.3),
        (2.0, 0.5, 0.5),
        (1.5, 0.2, 0.4),
        (1.5, 0.4, 0.2),
    ];
    for (length, curvature_1, curvature_2) in cases {
        let waist = cavity_waist(length, curvature_1, curvature_2, wavelength).unwrap();
        let (spot_1, spot_2) =
            mirror_spot_radii(length, curvature_1, curvature_2, wavelength).unwrap();
        assert!(waist.radius <= spot_1.min(spot_2));
    }
}

fn agrees(got: f32, expect: f64) {
    assert!((f64::from(got) - expect).abs() <= 1.0e-5 * expect.abs());
}

fn agrees_case(case64: (f64, f64, f64, f64), case32: (f32, f32, f32, f32)) {
    let (length, curvature_1, curvature_2, wavelength) = case64;
    let (length_32, curvature_1_32, curvature_2_32, wavelength_32) = case32;
    agrees(
        g_parameter(length_32, curvature_1_32).unwrap(),
        g_parameter(length, curvature_1).unwrap(),
    );
    let waist_32 = cavity_waist(length_32, curvature_1_32, curvature_2_32, wavelength_32).unwrap();
    let waist = cavity_waist(length, curvature_1, curvature_2, wavelength).unwrap();
    agrees(waist_32.radius, waist.radius);
    agrees(waist_32.position, waist.position);
    let (spot_1_32, spot_2_32) =
        mirror_spot_radii(length_32, curvature_1_32, curvature_2_32, wavelength_32).unwrap();
    let (spot_1, spot_2) = mirror_spot_radii(length, curvature_1, curvature_2, wavelength).unwrap();
    agrees(spot_1_32, spot_1);
    agrees(spot_2_32, spot_2);
    agrees(
        gouy_phase_one_pass(length_32, curvature_1_32, curvature_2_32).unwrap(),
        gouy_phase_one_pass(length, curvature_1, curvature_2).unwrap(),
    );
}

#[test]
fn f32_agrees_with_f64() {
    agrees_case((1.0_f64, 0.3, 0.3, 1.0e-6), (1.0_f32, 0.3, 0.3, 1.0e-6));
    agrees_case((2.0_f64, 0.5, 0.5, 1.0e-6), (2.0_f32, 0.5, 0.5, 1.0e-6));
    agrees_case((1.5_f64, 0.2, 0.4, 1.0e-6), (1.5_f32, 0.2, 0.4, 1.0e-6));
    agrees_case(
        (1.0_f64, -0.2, 0.6, 1.0e-6),
        (1.0_f32, -0.2, 0.6, 1.0e-6),
    );
}
