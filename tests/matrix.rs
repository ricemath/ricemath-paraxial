//! Tests of the matrix functions (seed): the replay of every fixture row with the routes O and
//! X, and the route P properties of ray transfer matrices.

#[cfg(test)]
mod common;

use common::{abcd, field, matrices, matrix, ray};
use ricemath_paraxial::matrix::{
    compose, curved_interface, curved_mirror, determinant, propagation, system_matrix, thin_lens,
    trace_ray,
};
use ricemath_paraxial::{Error, Float, Ray, RayMatrix};

fn counts(r: &common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_elements<T: Float>() -> [(usize, usize); 4] {
    [
        counts(&common::replay::<T, _>("propagation", |v, a| {
            propagation(a[0]).map(|m| field(v, &abcd(m)))
        })),
        counts(&common::replay::<T, _>("thin_lens", |v, a| {
            thin_lens(a[0]).map(|m| field(v, &abcd(m)))
        })),
        counts(&common::replay::<T, _>("curved_mirror", |v, a| {
            curved_mirror(a[0]).map(|m| field(v, &abcd(m)))
        })),
        counts(&common::replay::<T, _>("curved_interface", |v, a| {
            curved_interface(a[0], a[1], a[2]).map(|m| field(v, &abcd(m)))
        })),
    ]
}

fn replay_products<T: Float>() -> [(usize, usize); 4] {
    [
        counts(&common::replay::<T, _>("compose", |v, a| {
            compose(matrix(&a[0..4]), matrix(&a[4..8])).map(|m| field(v, &abcd(m)))
        })),
        counts(&common::replay::<T, _>("system_matrix", |v, a| {
            system_matrix(&matrices(a)).map(|m| field(v, &abcd(m)))
        })),
        counts(&common::replay::<T, _>("trace_ray", |v, a| {
            trace_ray(matrix(&a[0..4]), ray(&a[4..6]))
                .map(|r| field(v, &[("height", r.height), ("slope", r.slope)]))
        })),
        counts(&common::replay::<T, _>("determinant", |_, a| {
            determinant(matrix(&a[0..4]))
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_elements::<f64>(),
        [(27, 3), (40, 4), (27, 3), (87, 7)]
    );
    assert_eq!(
        replay_products::<f64>(),
        [(52, 4), (34, 2), (46, 4), (16, 4)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_elements::<f32>(),
        [(27, 3), (37, 5), (27, 3), (87, 7)]
    );
    assert_eq!(
        replay_products::<f32>(),
        [(52, 4), (31, 3), (46, 4), (16, 4)]
    );
}

fn same(a: f64, b: f64, k: f64) -> bool {
    common::close(a, b, k)
}

/// Route P: free propagation adds lengths, and a lens of focal length `f` followed by `f` of
/// free space sends a parallel ray to the axis.
#[test]
fn propagation_adds_and_a_lens_focuses() {
    let m = compose(propagation(0.75_f64).unwrap(), propagation(0.5).unwrap()).unwrap();
    assert_eq!(m, propagation(1.25).unwrap());
    for f in [0.05_f64, 0.5, 3.0, -2.0] {
        let m = compose(propagation(f).unwrap(), thin_lens(f).unwrap()).unwrap();
        let r = trace_ray(m, Ray::new(0.01, 0.0)).unwrap();
        assert!(Float::abs(r.height) <= 4.0 * f64::EPSILON * 0.01, "{f}");
        assert!(same(r.slope, -0.01 / f, 2.0), "{f}");
    }
}

/// Route P: the determinant of a product is the product of the determinants, and it is
/// `n1 / n2` for a refracting surface and 1 for the other elements.
#[test]
fn determinants_multiply() {
    let s = curved_interface(0.02_f64, 1.0, 1.5).unwrap();
    let t = curved_interface(-0.02_f64, 1.5, 1.0).unwrap();
    assert!(same(determinant(s).unwrap(), 1.0 / 1.5, 2.0));
    let lens = system_matrix(&[s, propagation(0.005).unwrap(), t]).unwrap();
    assert!(same(determinant(lens).unwrap(), 1.0, 8.0));
    for m in [thin_lens(0.2_f64).unwrap(), curved_mirror(-0.7).unwrap()] {
        assert!(same(determinant(m).unwrap(), 1.0, 0.0));
    }
}

/// Route P: a concave mirror of curvature `c` is a thin lens of focal length `1 / (2 c)`; a
/// flat surface between equal indices is the identity; the product is associative within
/// rounding; f32 agrees with f64.
#[test]
fn equivalences_and_f32() {
    assert_eq!(curved_mirror(0.25_f64).unwrap(), thin_lens(2.0).unwrap());
    assert_eq!(
        curved_interface(0.0_f32, 1.5, 1.5).unwrap(),
        RayMatrix::identity()
    );
    let (a, b, c) = (
        thin_lens(0.3_f64).unwrap(),
        propagation(0.2).unwrap(),
        curved_interface(0.05, 1.0, 1.6).unwrap(),
    );
    let left = compose(compose(c, b).unwrap(), a).unwrap();
    let right = compose(c, compose(b, a).unwrap()).unwrap();
    for (l, r) in abcd(left).iter().zip(abcd(right)) {
        assert!(Float::abs(l.1 - r.1) <= 8.0 * f64::EPSILON * (Float::abs(r.1) + 1.0));
    }
    let m64 = system_matrix(&[a, b, c]).unwrap();
    let m32 = system_matrix(&[
        thin_lens(0.3_f32).unwrap(),
        propagation(0.2).unwrap(),
        curved_interface(0.05, 1.0, 1.6).unwrap(),
    ])
    .unwrap();
    for (x, y) in abcd(m32).iter().zip(abcd(m64)) {
        assert!(Float::abs(f64::from(x.1) - y.1) <= 1e-6 * (Float::abs(y.1) + 1.0));
    }
}

/// Route P: the checks name the argument that fails, in the order of the arguments.
#[test]
fn errors_name_the_argument() {
    let bad = RayMatrix::new(1.0_f64, 0.0, f64::NAN, 1.0);
    let good = RayMatrix::<f64>::identity();
    assert!(matches!(
        compose(good, bad),
        Err(Error::InvalidInput { name: "first", .. })
    ));
    assert!(matches!(
        trace_ray(good, Ray::new(f64::INFINITY, 0.0)),
        Err(Error::InvalidInput { name: "ray", .. })
    ));
    assert!(matches!(
        curved_interface(0.1_f32, 1.0, 0.0),
        Err(Error::InvalidInput {
            name: "index_after",
            ..
        })
    ));
}
