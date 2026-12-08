//! Boundary checks at the three cavity and thin-lens places that cargo-mutants reports as not caught.

#[cfg(test)]
mod common;

use ricemath_paraxial::cavity::{gouy_phase_one_pass, round_trip_gouy};
use ricemath_paraxial::seidel::thin_lens_seidel;
use ricemath_paraxial::{Error, Float, RayMatrix};

fn g1_zero_only_in_confocal<T: Float>() {
    // Given confocal mirrors (curvature 1 / length, so g1 = g2 = +0 exactly) at
    // dyadic lengths, when the one-pass phase is evaluated, then it is pi/2 to the bit.
    let quarter = T::HALF * T::HALF;
    for length in [quarter, T::HALF, T::ONE, T::TWO, T::TWO * T::TWO] {
        let c = T::ONE / length;
        let phase = gouy_phase_one_pass(length, c, c).unwrap();
        assert_eq!(
            phase.to_f64().to_bits(),
            (T::PI * T::HALF).to_f64().to_bits()
        );
    }
    // Given g1 = +0 exactly and g2 not zero (either sign), then p = g1 g2 is a zero
    // and the cavity is at the edge of stability: no phase exists.
    for c2 in [T::HALF, T::ONE + T::HALF, T::ZERO] {
        assert!(matches!(
            gouy_phase_one_pass(T::ONE, T::ONE, c2),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn one_pass_phase_with_g1_exactly_zero_in_both_precisions() {
    g1_zero_only_in_confocal::<f64>();
    g1_zero_only_in_confocal::<f32>();
}

#[test]
fn round_trip_gouy_b_at_zero_and_at_the_smallest_subnormal() {
    // Given a stable half trace 1/2 (A = D = 1/2) and B exactly zero of either
    // sign, when the phase is evaluated, then no mode exists.
    for b in [0.0_f64, -0.0] {
        assert!(matches!(
            round_trip_gouy(RayMatrix::new(0.5_f64, b, -1.5, 0.5)),
            Err(Error::NoValue { .. })
        ));
    }
    // Given B = -(smallest subnormal), then the phase is 2 pi - pi/3 = 5 pi / 3;
    // given B = +(smallest subnormal), then it is pi/3.
    let tiny = f64::from_bits(1);
    let third = core::f64::consts::PI / 3.0;
    let negative = round_trip_gouy(RayMatrix::new(0.5_f64, -tiny, 1.5, 0.5)).unwrap();
    let positive = round_trip_gouy(RayMatrix::new(0.5_f64, tiny, -1.5, 0.5)).unwrap();
    assert!(common::close(negative, 5.0 * third, 8.0));
    assert!(common::close(positive, third, 8.0));
}

fn index_three_spherical<T: Float>() {
    // Given n = 3, shape 0 and position 0, the bracket is (n / (n - 1))^2 = 9/4 and
    // the spherical sum is h^4 P^3 times the bracket over 4. With power 2 and
    // height 1 this is 8 * 9 / 16 = 9/2, a dyadic value, so the result is exact.
    let three = T::TWO + T::ONE;
    let sums = thin_lens_seidel(T::TWO, three, T::ZERO, T::ZERO, T::ONE, T::ONE).unwrap();
    let expected = (T::TWO * T::TWO) + T::HALF;
    assert_eq!(
        sums.spherical.to_f64().to_bits(),
        expected.to_f64().to_bits()
    );
}

#[test]
fn index_three_spherical_sum_is_exact_in_both_precisions() {
    index_three_spherical::<f64>();
    index_three_spherical::<f32>();
}
