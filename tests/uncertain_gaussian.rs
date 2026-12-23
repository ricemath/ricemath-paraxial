//! Given / When / Then tests of the `_u` and `_propagate` forms of the `gaussian` functions.

#[cfg(test)]
mod common;

use ricemath_paraxial::gaussian::*;
use ricemath_paraxial::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// Given a point, when the _u call runs, then the value has the bits of the plain call.
#[test]
fn value_has_the_bits_of_the_plain_result() {
    let r = rayleigh_range_u(m(1e-3, 1e-5), m(1e-6, 1e-8), m(1.5, 0.01)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        rayleigh_range(1e-3_f64, 1e-6, 1.5).unwrap().to_bits()
    );
    let b = beam_radius_u(m(1e-3, 1e-5), m(3.0, 0.1), m(2.0, 0.1)).unwrap();
    assert_eq!(
        b.value.to_bits(),
        beam_radius(1e-3_f64, 3.0, 2.0).unwrap().to_bits()
    );
    let c = wavefront_curvature_u(m(3.0, 0.1), m(2.0, 0.1)).unwrap();
    assert_eq!(
        c.value.to_bits(),
        wavefront_curvature(3.0_f64, 2.0).unwrap().to_bits()
    );
    let g = gouy_phase_u(m(3.0, 0.1), m(2.0, 0.1)).unwrap();
    assert_eq!(
        g.value.to_bits(),
        gouy_phase(3.0_f64, 2.0).unwrap().to_bits()
    );
    let f = rayleigh_range_u(
        Measured::exact(1e-3_f32),
        Measured::exact(1e-6),
        Measured::exact(1.5),
    )
    .unwrap();
    assert_eq!(
        f.value.to_bits(),
        rayleigh_range(1e-3_f32, 1e-6, 1.5).unwrap().to_bits()
    );
}

/// Given all inputs exact, when the _u call runs, then `std_dev` is 0.
#[test]
fn exact_inputs_give_zero_std_dev() {
    let e = Measured::exact;
    assert_eq!(
        beam_radius_u(e(1e-3_f64), e(3.0), e(2.0))
            .unwrap()
            .std_dev
            .to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        gouy_phase_u(e(3.0), e(0.0)).unwrap().std_dev.to_bits(),
        0.0_f64.to_bits()
    );
}

/// Given a gradient, when compared to a central difference of the plain call, then they agree.
#[test]
fn gradient_matches_central_differences() {
    let x: [f64; 3] = [2e-3, 5.0, 1.7];
    let p = beam_radius_propagate(x, [0.0; 3], None).unwrap();
    for (i, (&xi, &gradient)) in x.iter().zip(&p.gradient).enumerate() {
        let h = 1e-6 * xi;
        let (mut a, mut b) = (x, x);
        *a.get_mut(i).unwrap() += h;
        *b.get_mut(i).unwrap() -= h;
        let d = (beam_radius(a[0], a[1], a[2]).unwrap() - beam_radius(b[0], b[1], b[2]).unwrap())
            / (2.0 * h);
        assert!(
            (gradient - d).abs() <= 1e-6 * d.abs().max(1e-12),
            "input {i}"
        );
    }
    let x: [f64; 2] = [3.0, 2.0];
    let p = wavefront_curvature_propagate(x, [0.0; 2], None).unwrap();
    let h: f64 = 1e-6;
    let d0 = (wavefront_curvature(x[0] + h, x[1]).unwrap()
        - wavefront_curvature(x[0] - h, x[1]).unwrap())
        / (2.0 * h);
    let d1 = (wavefront_curvature(x[0], x[1] + h).unwrap()
        - wavefront_curvature(x[0], x[1] - h).unwrap())
        / (2.0 * h);
    assert!((p.gradient[0] - d0).abs() < 1e-8 && (p.gradient[1] - d1).abs() < 1e-8);
    let p = gouy_phase_propagate(x, [0.0; 2], None).unwrap();
    let d0 =
        (gouy_phase(x[0] + h, x[1]).unwrap() - gouy_phase(x[0] - h, x[1]).unwrap()) / (2.0 * h);
    assert!((p.gradient[0] - d0).abs() < 1e-8);
}

/// Given a `std_dev` of 1/2 the value, when the _u call runs, then `near_limit` names the input.
#[test]
fn near_limit_names_the_input() {
    let r = rayleigh_range_u(m(1e-3, 1e-5), m(1e-6, 0.6e-6), m(1.0, 0.0)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "wavelength"));
    assert_eq!(w.to_string(), "near_limit: wavelength");
    assert!(r.to_string().contains("(warning: near_limit: wavelength)"));
    let g = gouy_phase_u(m(1.0, 0.1), m(-5.0, 100.0)).unwrap();
    assert!(g.warning.is_none(), "z has no limit");
}

/// Given a bad input, when the call runs, then the error is the right one.
#[test]
fn errors() {
    assert!(Measured::new(1.0, f64::NAN).is_err());
    assert!(Measured::new(1.0, f64::INFINITY).is_err());
    assert_eq!(
        Measured::new(1.0, -1.0).unwrap_err().to_string(),
        "std_dev is negative, infinite or NaN"
    );
    let e = rayleigh_range_propagate([1.0, 1.0, 1.0], [0.0, f64::NAN, 0.0], None).unwrap_err();
    assert_eq!(
        e,
        UncertainError::BadStdDev {
            input: "wavelength"
        }
    );
    assert!(e.to_string().contains("`wavelength`"));
    let e = gouy_phase_u(m(-1.0, 0.1), m(1.0, 0.1)).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
    let r = |a: f64, d: f64| Some([[d, a], [a, 1.0]]);
    assert!(matches!(
        gouy_phase_propagate([1.0, 1.0], [0.1; 2], r(0.5, 2.0)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        gouy_phase_propagate([1.0, 1.0], [0.1; 2], Some([[1.0, 0.5], [0.4, 1.0]])),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        gouy_phase_propagate([1.0, 1.0], [0.1; 2], Some([[1.0, 1.1], [1.1, 1.0]])),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(gouy_phase_propagate([1.0, 1.0], [0.1; 2], r(1.0, 1.0)).is_ok());
}

/// Given linked inputs, when the call runs, then full correlation adds the terms.
#[test]
fn correlation_is_used() {
    let x: [f64; 2] = [1.0, 1.0];
    let s: [f64; 2] = [0.1, 0.1];
    let ind = gouy_phase_propagate(x, s, None).unwrap().output.std_dev;
    let pos = gouy_phase_propagate(x, s, Some([[1.0, 1.0], [1.0, 1.0]]))
        .unwrap()
        .output
        .std_dev;
    let neg = gouy_phase_propagate(x, s, Some([[1.0, -1.0], [-1.0, 1.0]]))
        .unwrap()
        .output
        .std_dev;
    // gradient is [-0.5, 0.5]: positive correlation cancels, negative adds.
    assert!(pos < 1e-12);
    assert!((neg - 0.1).abs() < 1e-12);
    assert!((ind - 0.1 * 0.5_f64.sqrt()).abs() < 1e-12);
}
