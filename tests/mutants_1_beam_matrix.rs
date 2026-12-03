//! Tests that pin boundary behaviour of beam, matrix, lens and cavity functions.
use ricemath_paraxial::beam::{mode_matching_distances, mode_overlap};
use ricemath_paraxial::lens::thin_lens_image;
use ricemath_paraxial::matrix::{grin_medium, matrix_power, propagation, real_refract};
use ricemath_paraxial::{Complex, Error, Ray};

fn reason(e: Result<Ray<f64>, Error>) -> &'static str {
    match e {
        Err(Error::NoValue { reason }) => reason,
        other => panic!("expected NoValue, got {other:?}"),
    }
}

const MISS: &str = "the ray does not meet the near branch of the sphere";
const TIR: &str = "total internal reflection or no forward incidence";

#[test]
fn mode_overlap_halves_when_the_real_difference_overflows() {
    // Exact overlap: 4 im1 im2 / (dx^2 + (im1 + im2)^2) with dx = 3e308, im = 1e308: 4/13.
    let q1 = Complex::new(1.5e308_f64, 1e308);
    let q2 = Complex::new(-1.5e308_f64, 1e308);
    let r = mode_overlap(q1, q2).unwrap();
    assert!((r - 4.0 / 13.0).abs() < 1e-14, "{r}");
    // Unequal imaginary parts: dx = 3, im1 = 1, im2 = 1.2 (units of 1e308): 4.8 / (9 + 4.84).
    let q2 = Complex::new(-1.5e308_f64, 1.2e308);
    let r = mode_overlap(q1, q2).unwrap();
    assert!((r - 4.8 / 13.84).abs() < 1e-14, "{r}");
}

#[test]
fn mode_matching_threshold_uses_the_index() {
    // f0 = pi * 2 * 1e-6 / 1e-6 = 2 pi > 4: below the threshold.
    let r = mode_matching_distances(1e-3_f64, 1e-3, 4.0, 1e-6, 2.0);
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
    // f = 10 > 2 pi: both distances equal f + sqrt((f - f0)(f + f0)).
    let (d1, d2) = mode_matching_distances(1e-3_f64, 1e-3, 10.0, 1e-6, 2.0).unwrap();
    let f0 = 2.0 * core::f64::consts::PI;
    let x = ((10.0 - f0) * (10.0 + f0)).sqrt();
    assert!((d1 - (10.0 + x)).abs() < 1e-12 && (d2 - (10.0 + x)).abs() < 1e-12);
}

#[test]
fn thin_lens_image_branches_at_extreme_ratios() {
    let tiny = 1e-300_f64;
    let huge = 1e300_f64;
    let a = thin_lens_image(tiny, huge).unwrap();
    assert_eq!(a.distance.to_bits(), tiny.to_bits());
    let b = thin_lens_image(huge, tiny).unwrap();
    assert_eq!(b.distance.to_bits(), (-tiny).to_bits());
}

#[test]
fn grin_sinc_switches_at_one_ten_thousandth() {
    let m = grin_medium(1.0_f64, 1e-4).unwrap();
    let x = 1e-4_f64;
    assert_eq!(m.b.to_bits(), (x.sin() / x).to_bits());
}

#[test]
fn matrix_power_does_not_square_after_the_last_bit() {
    // m^4 has b = 1.2e308; one more squaring would overflow.
    let m = propagation(3e307_f64).unwrap();
    let p = matrix_power(m, 4).unwrap();
    assert_eq!(p.b.to_bits(), (1.2e308_f64).to_bits());
    let q = matrix_power(propagation(1.0_f64).unwrap(), 5).unwrap();
    assert_eq!(q.b.to_bits(), 5.0_f64.to_bits());
}

#[test]
fn real_refract_reports_each_rejection_with_its_own_reason() {
    // Ray misses the sphere (disc < 0, b > 0).
    assert_eq!(
        reason(real_refract(1.0, 1.0, 1.5, Ray::new(2.0, 0.0))),
        MISS
    );
    // Tangent ray: disc == 0 is not a miss; zero cos of incidence is rejected later.
    assert_eq!(reason(real_refract(1.0, 1.0, 2.0, Ray::new(1.0, 0.0))), TIR);
    // Equal indices: k is exactly 0 as well, and the ray is still rejected as a grazing one.
    assert_eq!(reason(real_refract(1.0, 1.0, 1.0, Ray::new(1.0, 0.0))), TIR);
    // Total internal reflection on a plane with forward incidence.
    assert_eq!(reason(real_refract(0.0, 1.5, 1.0, Ray::new(0.0, 1.0))), TIR);
}

#[test]
fn real_refract_accepts_exactly_the_critical_angle() {
    // sin I = c y = 0.5, mu = 2: k is exactly 0; the refracted ray runs along the tangent.
    let r = real_refract(0.5_f64, 2.0, 1.0, Ray::new(1.0, 0.0)).unwrap();
    assert!((r.slope - 3.0_f64.sqrt()).abs() < 1e-12, "{}", r.slope);
}
