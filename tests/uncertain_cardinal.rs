//! Given / When / Then tests of the `_u` forms of `system_image`, `matrix_from_cardinal`,
//! `cardinal_points` and `g_parameter`.

use ricemath_paraxial::RayMatrix;
use ricemath_paraxial::cardinal::*;
use ricemath_paraxial::cavity::*;
use ricemath_paraxial::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
fn e(v: f64) -> Measured<f64> {
    Measured::exact(v)
}

/// Given a point, when the _u call runs, then the value has the bits of the plain call and exact inputs give 0.
#[test]
fn bits_and_exact() {
    let mat = RayMatrix::new(0.9_f64, 0.3, -2.0, 1.1);
    let p = system_image(mat, 1.3).unwrap();
    let r = system_image_u([e(0.9), e(0.3), e(-2.0), e(1.1)], e(1.3)).unwrap();
    assert_eq!(r.distance.unwrap().value.to_bits(), p.distance.to_bits());
    assert_eq!(r.magnification.unwrap().std_dev, 0.0);
    let c = cardinal_points(mat, 1.0, 1.5).unwrap();
    let r = cardinal_points_u([e(0.9), e(0.3), e(-2.0), e(1.1)], e(1.0), e(1.5)).unwrap();
    assert_eq!(
        r.back_nodal_point.unwrap().value.to_bits(),
        c.back_nodal_point.to_bits()
    );
    assert_eq!(r.power.unwrap().std_dev, 0.0);
    let mm = matrix_from_cardinal(2.0_f64, 0.1, 0.2, 1.0, 1.5).unwrap();
    let r = matrix_from_cardinal_u(e(2.0), e(0.1), e(0.2), e(1.0), e(1.5)).unwrap();
    assert_eq!(r.b.unwrap().value.to_bits(), mm.b.to_bits());
    let g = g_parameter_u(e(0.5), e(1.0)).unwrap();
    assert_eq!(
        g.value.to_bits(),
        g_parameter(0.5_f64, 1.0).unwrap().to_bits()
    );
    assert_eq!(g.std_dev, 0.0);
}

/// Given a gradient, when compared with a central difference of the plain call, then they agree.
#[test]
fn gradient_matches_difference() {
    let x = [0.9_f64, 0.3, -2.0, 1.1, 1.3];
    let r = system_image_propagate(x, [0.0; 5], None).unwrap();
    let grad = r.distance.unwrap().gradient;
    for i in 0..5 {
        let f = |d: f64| {
            let mut y = x;
            y[i] += d;
            system_image(RayMatrix::new(y[0], y[1], y[2], y[3]), y[4])
                .unwrap()
                .distance
        };
        let h = 1e-6;
        let fd = (f(h) - f(-h)) / (2.0 * h);
        assert!(
            (fd - grad[i]).abs() < 1e-6 * (1.0 + fd.abs()),
            "{i}: {fd} {}",
            grad[i]
        );
    }
    let p = matrix_from_cardinal_propagate([2.0_f64, 0.1, 0.2, 1.0, 1.5], [0.0; 5], None).unwrap();
    let gb = p.b.unwrap().gradient;
    for i in 0..5 {
        let f = |d: f64| {
            let mut y = [2.0_f64, 0.1, 0.2, 1.0, 1.5];
            y[i] += d;
            matrix_from_cardinal(y[0], y[1], y[2], y[3], y[4])
                .unwrap()
                .b
        };
        let h = 1e-6;
        let fd = (f(h) - f(-h)) / (2.0 * h);
        assert!(
            (fd - gb[i]).abs() < 1e-6 * (1.0 + fd.abs()),
            "{i}: {fd} {}",
            gb[i]
        );
    }
}

/// Given linked inputs, when the call runs, then the `std_dev` uses the correlation.
#[test]
fn correlation_is_used() {
    let r = [[1.0, 1.0], [1.0, 1.0]];
    let p = g_parameter_propagate([0.5_f64, 1.0], [0.01, 0.01], Some(r)).unwrap();
    // g = 1 - L c: gradient (-1, -0.5), fully correlated: 1.5 * 0.01
    assert!((p.output.std_dev - 0.015).abs() < 1e-15);
}

/// Given a value within 2 `std_dev` of 0 for a positive input, when the call runs, then `near_limit` names it.
#[test]
fn near_limit_names_input() {
    let g = g_parameter_u(m(0.01, 0.01), e(1.0)).unwrap();
    let w = g.warning.unwrap();
    assert_eq!(w.kind, WarningKind::NearLimit);
    assert_eq!(w.input, "length");
    let c = cardinal_points_u([e(1.0), e(0.0), e(-2.0), e(1.0)], e(1.0), m(0.1, 0.1)).unwrap();
    assert_eq!(c.power.unwrap().warning.unwrap().input, "index_out");
}

/// Given a bad `std_dev` or a plain error, when the call runs, then it is an error.
#[test]
fn errors() {
    assert!(matches!(
        g_parameter_propagate([1.0_f64, 1.0], [-1.0, 0.0], None),
        Err(UncertainError::BadStdDev { input: "length" })
    ));
    assert!(matches!(
        cardinal_points_u([e(1.0), e(0.0), e(0.0), e(1.0)], e(1.0), e(1.0)),
        Err(UncertainError::Plain(_))
    ));
}
