//! Pins the boundaries next to three mutants that no test can tell from the real code.
use ricemath_paraxial::RayMatrix;
use ricemath_paraxial::cavity::{gouy_phase_one_pass, round_trip_gouy};

#[test]
fn confocal_one_pass_is_half_pi() {
    let p = gouy_phase_one_pass(1.0_f64, 1.0, 1.0).unwrap();
    assert_eq!(p.to_bits(), core::f64::consts::FRAC_PI_2.to_bits());
}

#[test]
fn round_trip_with_zero_b_has_no_value() {
    assert!(round_trip_gouy(RayMatrix::new(0.5_f64, 0.0, 0.0, 0.5)).is_err());
}
