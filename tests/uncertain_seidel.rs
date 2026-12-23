//! Given the `_propagate` forms of `seidel`, when they run, then the values have the bits of the
//! plain results and each gradient agrees with a central difference of the plain call.

use ricemath_paraxial::seidel::{
    best_form_shape, best_form_shape_propagate, stop_shift_seidel, stop_shift_seidel_propagate,
    surface_seidel, surface_seidel_propagate, thin_lens_seidel, thin_lens_seidel_propagate,
};
use ricemath_paraxial::{Ray, SeidelSums};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-5 * (1.0 + b.abs())
}

fn arr(s: SeidelSums<f64>) -> [f64; 5] {
    [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]
}

fn check<const N: usize>(x: [f64; N], plain: impl Fn([f64; N]) -> [f64; 5], grad: [[f64; N]; 5]) {
    for i in 0..N {
        let h = 1e-6 * (1.0 + x[i].abs());
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let (pa, pb) = (plain(a), plain(b));
        for k in 0..5 {
            assert!(close(grad[k][i], (pa[k] - pb[k]) / (2.0 * h)), "{k} {i}");
        }
    }
}

#[test]
fn surface_seidel_gradient_and_bits() {
    let x = [10.0_f64, 1.0, 1.5, 0.01, 0.02, 0.003, 0.1];
    let f = |v: [f64; 7]| {
        arr(surface_seidel(v[0], v[1], v[2], Ray::new(v[3], v[4]), Ray::new(v[5], v[6])).unwrap())
    };
    let p = surface_seidel_propagate(x, [0.0; 7], None).unwrap();
    for (o, v) in p.outputs.iter().zip(f(x)) {
        assert_eq!(o.unwrap().value.to_bits(), v.to_bits());
    }
    check(x, f, p.gradient);
}

#[test]
fn stop_shift_and_thin_lens_gradient_and_bits() {
    let x = [1.0_f64, 0.5, 0.2, 0.1, 0.3, 0.5];
    let f = |v: [f64; 6]| {
        let s = SeidelSums {
            spherical: v[0],
            coma: v[1],
            astigmatism: v[2],
            petzval: v[3],
            distortion: v[4],
        };
        arr(stop_shift_seidel(s, v[5]).unwrap())
    };
    let p = stop_shift_seidel_propagate(x, [0.0; 6], None).unwrap();
    for (o, v) in p.outputs.iter().zip(f(x)) {
        assert_eq!(o.unwrap().value.to_bits(), v.to_bits());
    }
    check(x, f, p.gradient);

    let y = [10.0_f64, 1.5, 0.5, 0.2, 0.01, 0.001];
    let g = |v: [f64; 6]| arr(thin_lens_seidel(v[0], v[1], v[2], v[3], v[4], v[5]).unwrap());
    let q = thin_lens_seidel_propagate(y, [0.0; 6], None).unwrap();
    for (o, v) in q.outputs.iter().zip(g(y)) {
        assert_eq!(o.unwrap().value.to_bits(), v.to_bits());
    }
    check(y, g, q.gradient);
}

#[test]
fn best_form_shape_gradient_and_bits() {
    let x = [1.5_f64, 0.5];
    let p = best_form_shape_propagate(x, [0.0; 2], None).unwrap();
    assert_eq!(
        p.output.value.to_bits(),
        best_form_shape(x[0], x[1]).unwrap().to_bits()
    );
    for i in 0..2 {
        let h = 1e-6;
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let d = (best_form_shape(a[0], a[1]).unwrap() - best_form_shape(b[0], b[1]).unwrap())
            / (2.0 * h);
        assert!(close(p.gradient[i], d));
    }
}
