//! Boundary checks next to the three equivalent cavity and thin-lens mutations.

#[cfg(test)]
mod common;

use ricemath_paraxial::cavity::{gouy_phase_one_pass, round_trip_gouy};
use ricemath_paraxial::seidel::thin_lens_seidel;
use ricemath_paraxial::{Error, Float, RayMatrix};

fn one_pass_sign_branches<T: Float>() {
    // Given confocal mirrors at a length other than one (g1 = g2 = +0 exactly),
    // when the one-pass phase is evaluated, then it is pi/2 to the bit.
    let phase = gouy_phase_one_pass(T::TWO, T::HALF, T::HALF).unwrap();
    assert_eq!(
        phase.to_f64().to_bits(),
        (T::PI * T::HALF).to_f64().to_bits()
    );

    // Given g1 = g2 = -1/2 (length 1, curvatures 3/2), then the phase is 2 pi / 3:
    // cos(phase) = -sqrt(g1 g2) = -1/2 on the negative-g branch.
    let three_halves = T::ONE + T::HALF;
    let negative = gouy_phase_one_pass(T::ONE, three_halves, three_halves).unwrap();
    let third = core::f64::consts::PI / 3.0;
    let bound = 8.0 * common::eps::<T>() * 2.0 * third;
    assert!(common::within(
        (negative.to_f64() - 2.0 * third).abs(),
        bound
    ));

    // Given g1 = g2 = +1/2 (length 1, curvatures 1/2), then the phase is pi / 3.
    let positive = gouy_phase_one_pass(T::ONE, T::HALF, T::HALF).unwrap();
    assert!(common::within((positive.to_f64() - third).abs(), bound));
}

#[test]
fn one_pass_phase_on_both_g_branches_and_confocal_in_both_precisions() {
    one_pass_sign_branches::<f64>();
    one_pass_sign_branches::<f32>();
}

#[test]
fn round_trip_gouy_smallest_nonzero_b_takes_the_sign_branch() {
    // Given the smallest positive subnormal B, when the phase is evaluated,
    // then B is not zero and the positive branch gives pi/2; -B gives 3 pi / 2.
    let tiny = f64::from_bits(1);
    let positive = round_trip_gouy(RayMatrix::new(0.0_f64, tiny, -1.0, 0.0)).unwrap();
    let negative = round_trip_gouy(RayMatrix::new(0.0_f64, -tiny, 1.0, 0.0)).unwrap();
    assert_eq!(positive.to_bits(), core::f64::consts::FRAC_PI_2.to_bits());
    assert!(common::close(
        negative,
        3.0 * core::f64::consts::FRAC_PI_2,
        4.0
    ));
    // Given B exactly zero of either sign, then no mode exists.
    for b in [0.0_f64, -0.0] {
        assert!(matches!(
            round_trip_gouy(RayMatrix::new(0.0_f64, b, -1.0, 0.0)),
            Err(Error::NoValue { .. })
        ));
    }
}

fn index_two_spherical<T: Float>() {
    // Given n = 2, unit power, height and Lagrange invariant, the bracket is
    // 4 + 2 s^2 + 6 s p + 4 p^2, and the spherical sum is the bracket over 4.
    // Each value below is a dyadic rational, so the results are exact.
    let quarter = T::HALF * T::HALF;
    for (shape, position, expected) in [
        (T::ONE, T::ZERO, T::ONE + T::HALF),
        (T::ZERO, T::ONE, T::TWO),
        (T::ONE, T::ONE, T::TWO * T::TWO),
        (-T::ONE, T::ONE, T::ONE),
        (T::HALF, T::ZERO, T::ONE + quarter * T::HALF),
    ] {
        let sums = thin_lens_seidel(T::ONE, T::TWO, shape, position, T::ONE, T::ONE).unwrap();
        assert_eq!(
            sums.spherical.to_f64().to_bits(),
            expected.to_f64().to_bits()
        );
    }
}

#[test]
fn index_two_spherical_sums_are_exact_in_both_precisions() {
    index_two_spherical::<f64>();
    index_two_spherical::<f32>();
}
