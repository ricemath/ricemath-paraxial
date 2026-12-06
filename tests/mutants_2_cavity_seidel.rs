//! Observable boundary checks for the cavity and thin-lens equivalent mutations.

#[cfg(test)]
mod common;

use ricemath_paraxial::cavity::{gouy_phase_one_pass, round_trip_gouy};
use ricemath_paraxial::seidel::thin_lens_seidel;
use ricemath_paraxial::{Error, Float, RayMatrix};

fn confocal_boundary<T: Float>() {
    // Given exact confocal mirrors, when evaluated, then the phase is pi/2.
    let phase = gouy_phase_one_pass(T::ONE, T::ONE, T::ONE).unwrap();
    assert_eq!(
        phase.to_f64().to_bits(),
        (T::PI * T::HALF).to_f64().to_bits()
    );

    // Given only one confocal mirror, then both adjacent edges are unstable.
    for other in [T::HALF, T::TWO] {
        for (c1, c2) in [(T::ONE, other), (other, T::ONE)] {
            assert!(matches!(
                gouy_phase_one_pass(T::ONE, c1, c2),
                Err(Error::NoValue { .. })
            ));
        }
    }
}

#[test]
fn confocal_phase_and_nonconfocal_edges_in_both_precisions() {
    confocal_boundary::<f64>();
    confocal_boundary::<f32>();
}

fn round_trip_boundary<T: Float>() {
    // Given a determinant-one matrix with either sign of zero B, then no mode exists.
    for b in [T::ZERO, -T::ZERO] {
        assert!(matches!(
            round_trip_gouy(RayMatrix::new(T::ONE, b, T::ZERO, T::ONE)),
            Err(Error::NoValue { .. })
        ));
        // Isolate the B check with a strictly interior half trace.
        assert!(matches!(
            round_trip_gouy(RayMatrix::new(T::ZERO, b, -T::ONE, T::ZERO)),
            Err(Error::NoValue { .. })
        ));
    }
    // Given quarter-turn matrices with either sign of B, then the branch is observable.
    let positive = round_trip_gouy(RayMatrix::new(T::ZERO, T::ONE, -T::ONE, T::ZERO)).unwrap();
    let negative = round_trip_gouy(RayMatrix::new(T::ZERO, -T::ONE, T::ONE, T::ZERO)).unwrap();
    assert_eq!(
        positive.to_f64().to_bits(),
        (T::PI * T::HALF).to_f64().to_bits()
    );
    assert!(common::close(
        negative.to_f64(),
        (T::PI + T::PI * T::HALF).to_f64(),
        0.0
    ));
}

#[test]
fn round_trip_zero_b_and_phase_branches_in_both_precisions() {
    round_trip_boundary::<f64>();
    round_trip_boundary::<f32>();
}

fn symmetric_lens<T: Float>() {
    // Given index two, unit power and height, and zero shape and position,
    // when the thin-lens sums are evaluated, then the spherical sum is exactly one.
    let sums = thin_lens_seidel(T::ONE, T::TWO, T::ZERO, T::ZERO, T::ONE, T::ONE).unwrap();
    for (actual, expected) in [
        (sums.spherical, T::ONE),
        (sums.coma, T::ZERO),
        (sums.astigmatism, T::ONE),
        (sums.petzval, T::HALF),
        (sums.distortion, T::ZERO),
    ] {
        assert_eq!(actual.to_f64().to_bits(), expected.to_f64().to_bits());
    }
}

#[test]
fn symmetric_unit_lens_has_exact_sums_in_both_precisions() {
    symmetric_lens::<f64>();
    symmetric_lens::<f32>();
}
