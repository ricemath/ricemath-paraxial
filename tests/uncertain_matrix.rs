//! Given the `_u` forms of `matrix` and `lens::secondary_spectrum`, when they run, then the values
//! have the bits of the plain results and the gradient agrees with a difference of the plain call.

use ricemath_paraxial::Ray;
use ricemath_paraxial::lens::{secondary_spectrum, secondary_spectrum_propagate};
use ricemath_paraxial::matrix::{
    grin_medium, grin_medium_propagate, real_refract, real_refract_propagate, thin_lens,
    thin_lens_u,
};
use ricemath_paraxial::uncertain::Measured;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * (1.0 + b.abs())
}

#[test]
fn refract_gradient_and_bits() {
    let x = [10.0_f64, 1.0, 1.5, 0.01, 0.05];
    let p = real_refract_propagate(x, [0.0; 5], None).unwrap();
    let plain = real_refract(x[0], x[1], x[2], Ray::new(x[3], x[4])).unwrap();
    assert_eq!(
        p.outputs[0].unwrap().value.to_bits(),
        plain.height.to_bits()
    );
    assert_eq!(p.outputs[1].unwrap().value.to_bits(), plain.slope.to_bits());
    for i in 0..5 {
        let h = 1e-6;
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let ra = real_refract(a[0], a[1], a[2], Ray::new(a[3], a[4])).unwrap();
        let rb = real_refract(b[0], b[1], b[2], Ray::new(b[3], b[4])).unwrap();
        assert!(close(
            p.gradient[0][i],
            (ra.height - rb.height) / (2.0 * h),
            1e-6
        ));
        assert!(close(
            p.gradient[1][i],
            (ra.slope - rb.slope) / (2.0 * h),
            1e-6
        ));
    }
}

#[test]
fn grin_gradient_across_the_series_seam() {
    for (l, g) in [(0.1_f64, 2.0), (0.1, 0.005), (0.1, 0.0), (1.0, 3e-4)] {
        let p = grin_medium_propagate([l, g], [0.0; 2], None).unwrap();
        let h = 1e-6;
        let a = grin_medium(l, g + h).unwrap();
        let (b, step) = if g - h < 0.0 {
            (grin_medium(l, g).unwrap(), h)
        } else {
            (grin_medium(l, g - h).unwrap(), 2.0 * h)
        };
        assert!(close(p.gradient[1][1], (a.b - b.b) / step, 1e-4), "{l} {g}");
        assert!(close(p.gradient[2][1], (a.c - b.c) / step, 1e-4), "{l} {g}");
    }
}

#[test]
fn thin_lens_pole_is_unavailable() {
    let r = thin_lens_u(Measured::new(0.1_f64, 0.06).unwrap());
    assert!(r.is_err());
    let ok = thin_lens_u(Measured::new(0.1_f64, 0.001).unwrap()).unwrap();
    assert_eq!(
        ok[2].unwrap().value.to_bits(),
        thin_lens(0.1_f64).unwrap().c.to_bits()
    );
}

#[test]
fn secondary_spectrum_bits_and_gradient() {
    let x = [0.1_f64, 0.54, 64.0, 0.56, 36.0];
    let p = secondary_spectrum_propagate(x, [0.0; 5], None).unwrap();
    let v = secondary_spectrum(x[0], x[1], x[2], x[3], x[4]).unwrap();
    assert_eq!(p.output.value.to_bits(), v.to_bits());
    assert_eq!(p.output.std_dev, 0.0);
    let h = 1e-6;
    let (mut a, mut b) = (x, x);
    a[2] += h;
    b[2] -= h;
    let d = (secondary_spectrum(a[0], a[1], a[2], a[3], a[4]).unwrap()
        - secondary_spectrum(b[0], b[1], b[2], b[3], b[4]).unwrap())
        / (2.0 * h);
    assert!(close(p.gradient[2], d, 1e-6));
}
