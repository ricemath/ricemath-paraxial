//! Given measured inputs, the `_u` forms of `modes` return the plain value and the first-order spread.

#[cfg(test)]
mod common;

use ricemath_paraxial::modes::{
    elliptical_gauss_amplitude, elliptical_gauss_amplitude_u, hermite_gauss_amplitude,
    hermite_gauss_amplitude_u, hermite_gauss_intensity, hermite_gauss_intensity_u,
    laguerre_gauss_amplitude, laguerre_gauss_amplitude_u, laguerre_gauss_intensity,
    laguerre_gauss_intensity_u,
};
use ricemath_paraxial::uncertain::{Measured, UncertainError, WarningKind};

const E: fn(f64) -> Measured<f64> = Measured::exact;

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs(), "{a} {b}");
}

/// Given the lowest mode on the axis, when the waist has a spread, then the spread is the analytic one.
#[test]
fn the_lowest_mode_has_the_analytic_spread_in_the_waist() {
    let (w, s) = (1e-3, 1e-5);
    let i =
        hermite_gauss_intensity_u(0, 0, E(0.0), E(0.0), E(0.0), m(w, s), E(1e-6), E(1.0)).unwrap();
    // I = 2 / (pi w^2): dI/dw = -2 I / w.
    close(i.std_dev, 2.0 * i.value * s / w);
    let a =
        hermite_gauss_amplitude_u(0, 0, E(0.0), E(0.0), E(0.0), m(w, s), E(1e-6), E(1.0)).unwrap();
    // re = sqrt(2 / pi) / w: d re / dw = -re / w. The imaginary part is 0 for each waist.
    close(a[0].std_dev, a[0].value * s / w);
    assert_eq!(a[1].std_dev.to_bits(), 0.0_f64.to_bits());
}

/// Given an off-axis point, when x and the waist have spreads, then the two parts add in quadrature.
#[test]
fn the_intensity_spread_adds_the_parts_in_quadrature() {
    let (x, sx, w, sw) = (4e-4, 1e-5, 1e-3, 2e-5);
    let l = laguerre_gauss_intensity_u(0, 0, m(x, sx), E(0.3), E(0.0), m(w, sw), E(1e-6), E(1.0))
        .unwrap();
    // I = 2 / (pi w^2) exp(-2 r^2 / w^2).
    let dx = -4.0 * x / (w * w) * l.value;
    let dw = (-2.0 / w + 4.0 * x * x / (w * w * w)) * l.value;
    close(l.std_dev, libm::hypot(dx * sx, dw * sw));
}

/// Given each form, when the inputs are exact, then the value is the plain result bit for bit.
#[test]
fn the_value_is_the_plain_result_bit_for_bit() {
    let a = hermite_gauss_amplitude_u(
        1,
        2,
        m(1e-4, 1e-6),
        E(2e-4),
        m(0.1, 1e-3),
        E(1e-3),
        E(1e-6),
        E(1.0),
    )
    .unwrap();
    let p = hermite_gauss_amplitude(1, 2, 1e-4_f64, 2e-4, 0.1, 1e-3, 1e-6, 1.0).unwrap();
    assert_eq!(
        (a[0].value.to_bits(), a[1].value.to_bits()),
        (p.0.to_bits(), p.1.to_bits())
    );
    let a = laguerre_gauss_amplitude_u(
        1,
        -2,
        m(1e-4, 1e-6),
        E(0.5),
        m(0.1, 1e-3),
        E(1e-3),
        E(1e-6),
        E(1.0),
    )
    .unwrap();
    let p = laguerre_gauss_amplitude(1, -2, 1e-4_f64, 0.5, 0.1, 1e-3, 1e-6, 1.0).unwrap();
    assert_eq!(
        (a[0].value.to_bits(), a[1].value.to_bits()),
        (p.0.to_bits(), p.1.to_bits())
    );
    let i = hermite_gauss_intensity_u(
        1,
        2,
        m(1e-4, 1e-6),
        E(2e-4),
        E(0.1),
        E(1e-3),
        E(1e-6),
        E(1.0),
    )
    .unwrap();
    let p = hermite_gauss_intensity(1, 2, 1e-4_f64, 2e-4, 0.1, 1e-3, 1e-6, 1.0).unwrap();
    assert_eq!(i.value.to_bits(), p.to_bits());
    let i = laguerre_gauss_intensity_u(
        1,
        2,
        m(1e-4, 1e-6),
        E(0.2),
        E(0.1),
        E(1e-3),
        E(1e-6),
        E(1.0),
    )
    .unwrap();
    let p = laguerre_gauss_intensity(1, 2, 1e-4_f64, 0.2, 0.1, 1e-3, 1e-6, 1.0).unwrap();
    assert_eq!(i.value.to_bits(), p.to_bits());
    let e = elliptical_gauss_amplitude_u(
        [m(1e-4, 1e-6), E(0.0), E(0.1)],
        [E(1e-3), m(2e-3, 1e-5)],
        [E(0.0), E(0.0)],
        E(1e-6),
        E(1.0),
    )
    .unwrap();
    let p =
        elliptical_gauss_amplitude(1e-4_f64, 0.0, 0.1, 1e-3, 2e-3, 0.0, 0.0, 1e-6, 1.0).unwrap();
    assert_eq!(
        (e[0].value.to_bits(), e[1].value.to_bits()),
        (p.0.to_bits(), p.1.to_bits())
    );
    assert!(e[0].std_dev > 0.0);
}

/// Given a circular elliptical beam on the axis, when a waist has a spread, then the spread is analytic.
#[test]
fn the_elliptical_beam_matches_the_analytic_slope() {
    let (w, s) = (1e-3, 1e-5);
    let e =
        elliptical_gauss_amplitude_u([E(0.0); 3], [m(w, s), E(w)], [E(0.0); 2], E(1e-6), E(1.0))
            .unwrap();
    // re = sqrt(2 / pi) / sqrt(wx wy) on the axis: d re / d wx = -re / (2 wx).
    close(e[0].std_dev, 0.5 * e[0].value * s / w);
}

/// Given an input the plain call refuses, when the form runs, then the error is the plain one.
#[test]
fn a_bad_input_gives_the_plain_error() {
    let r = hermite_gauss_intensity_u(0, 0, E(0.0), E(0.0), E(0.0), E(-1.0), E(1e-6), E(1.0));
    assert!(matches!(r, Err(UncertainError::Plain(_))));
}

/// Given a spread that reaches the end of the range, when the form runs, then a near-limit warning names the input.
#[test]
fn a_spread_near_the_edge_of_the_range_warns() {
    let i = hermite_gauss_intensity_u(0, 0, E(0.0), E(0.0), E(0.0), m(1e-3, 6e-4), E(1e-6), E(1.0))
        .unwrap();
    let w = i.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "waist_radius"));
}

/// Given an f32 input, when the form runs, then the value is the plain f32 result.
#[test]
fn the_f32_form_keeps_the_plain_value() {
    let w = Measured::new(1e-3_f32, 1e-5).unwrap();
    let e = Measured::exact;
    let i =
        hermite_gauss_intensity_u(0, 0, e(0.0_f32), e(0.0), e(0.0), w, e(1e-6), e(1.0)).unwrap();
    let p = hermite_gauss_intensity(0, 0, 0.0_f32, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
    assert_eq!(i.value.to_bits(), p.to_bits());
    assert!(i.std_dev > 0.0);
}

/// Given the lowest Laguerre mode on axis, when its waist is measured, then the spread is analytic.
#[test]
fn the_laguerre_amplitude_has_the_analytic_spread_in_the_waist() {
    let (w, s) = (1e-3, 1e-5);
    let a = laguerre_gauss_amplitude_u(
        0, 0, E(0.0), E(0.0), E(0.0), m(w, s), E(1e-6), E(1.0),
    )
    .unwrap();
    // re = sqrt(2 / pi) / w on axis: d re / dw = -re / w.
    close(a[0].std_dev, a[0].value * s / w);
    assert_eq!(a[1].std_dev.to_bits(), 0.0_f64.to_bits());
}
