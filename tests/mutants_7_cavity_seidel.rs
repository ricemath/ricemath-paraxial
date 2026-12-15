//! Pins the boundaries next to three mutants that no test can tell from the real code.
use ricemath_paraxial::RayMatrix;
use ricemath_paraxial::cavity::{gouy_phase_one_pass, round_trip_gouy};

#[test]
fn confocal_one_pass_is_half_pi_f32() {
    let p = gouy_phase_one_pass(1.0_f32, 1.0, 1.0).unwrap();
    assert_eq!(p.to_bits(), core::f32::consts::FRAC_PI_2.to_bits());
}

#[test]
fn round_trip_zero_b_is_error_f32() {
    assert!(round_trip_gouy(RayMatrix::new(0.25_f32, 0.0, 0.0, 0.25)).is_err());
}
