//! Tests of the `_u` and `_propagate` forms of `waist_after_system` and `mode_matching_distances`.
use ricemath_paraxial::beam::*;
use ricemath_paraxial::uncertain::Measured;
use ricemath_paraxial::{RayMatrix, Waist};

const W: [f64; 9] = [0.9, 0.4, -0.7, 1.3, 1e-3, -0.2, 1e-6, 1.0, 1.5];
const M: [f64; 5] = [1e-3, 2e-3, 10.0, 1e-6, 1.0];

fn plain_waist(x: [f64; 9]) -> (f64, f64) {
    let w = waist_after_system(
        RayMatrix::new(x[0], x[1], x[2], x[3]),
        Waist::new(x[4], x[5]),
        x[6],
        x[7],
        x[8],
    )
    .unwrap();
    (w.radius, w.position)
}

#[test]
fn exact_inputs_give_plain_bits_and_zero_std_dev() {
    let r = waist_after_system_propagate(W, [0.0; 9], None).unwrap();
    let (a, b) = plain_waist(W);
    let (ra, rb) = (r.radius.unwrap(), r.position.unwrap());
    assert_eq!(ra.output.value.to_bits(), a.to_bits());
    assert_eq!(rb.output.value.to_bits(), b.to_bits());
    assert_eq!(ra.output.std_dev, 0.0);
    let e = Measured::exact;
    let u = mode_matching_distances_u(e(M[0]), e(M[1]), e(M[2]), e(M[3]), e(M[4])).unwrap();
    let (d1, d2) = mode_matching_distances(M[0], M[1], M[2], M[3], M[4]).unwrap();
    assert_eq!(u.distance_in.unwrap().value.to_bits(), d1.to_bits());
    assert_eq!(u.distance_out.unwrap().value.to_bits(), d2.to_bits());
    assert_eq!(u.distance_in.unwrap().std_dev, 0.0);
}

#[test]
fn waist_gradient_matches_central_difference() {
    let r = waist_after_system_propagate(W, [0.0; 9], None).unwrap();
    let (ra, rb) = (r.radius.unwrap(), r.position.unwrap());
    for i in 0..9 {
        let (mut a, mut b) = (W, W);
        let d = 1e-6 * W[i].abs();
        a[i] += d;
        b[i] -= d;
        let (fa, fb) = (plain_waist(a), plain_waist(b));
        let g0 = (fa.0 - fb.0) / (2.0 * d);
        let g1 = (fa.1 - fb.1) / (2.0 * d);
        assert!(
            (g0 - ra.gradient[i]).abs() <= 1e-5 * g0.abs().max(1e-9),
            "radius {i}"
        );
        assert!(
            (g1 - rb.gradient[i]).abs() <= 1e-5 * g1.abs().max(1e-9),
            "position {i}"
        );
    }
}

#[test]
fn matching_gradient_matches_central_difference() {
    let r = mode_matching_distances_propagate(M, [0.0; 5], None).unwrap();
    let (r1, r2) = (r.distance_in.unwrap(), r.distance_out.unwrap());
    for i in 0..5 {
        let (mut a, mut b) = (M, M);
        let d = 1e-6 * M[i].abs();
        a[i] += d;
        b[i] -= d;
        let f = |x: [f64; 5]| mode_matching_distances(x[0], x[1], x[2], x[3], x[4]).unwrap();
        let (fa, fb) = (f(a), f(b));
        let g0 = (fa.0 - fb.0) / (2.0 * d);
        let g1 = (fa.1 - fb.1) / (2.0 * d);
        assert!(
            (g0 - r1.gradient[i]).abs() <= 1e-5 * g0.abs().max(1e-9),
            "in {i}"
        );
        assert!(
            (g1 - r2.gradient[i]).abs() <= 1e-5 * g1.abs().max(1e-9),
            "out {i}"
        );
    }
}

#[test]
fn matching_threshold_edge_warns_or_is_unavailable() {
    let e = Measured::exact;
    let f0 = ((core::f64::consts::PI * 1.0) * 1e-3) * (2e-3 / 1e-6);
    // focal length exactly at the threshold: infinite slope for the input with std_dev > 0
    let r = mode_matching_distances_u(
        e(1e-3),
        e(2e-3),
        Measured::new(f0, 1e-3).unwrap(),
        e(1e-6),
        e(1.0),
    )
    .unwrap();
    assert!(r.distance_in.is_err() || r.distance_in.unwrap().warning.is_some());
    // inside the range, within 2 std_dev of the edge: normal result with a warning
    let r = mode_matching_distances_u(
        e(1e-3),
        e(2e-3),
        Measured::new(f0 * 1.001, 1e-2).unwrap(),
        e(1e-6),
        e(1.0),
    )
    .unwrap();
    assert!(r.distance_in.unwrap().warning.is_some());
    // far from the edge: no warning
    let r = mode_matching_distances_u(
        e(1e-3),
        e(2e-3),
        Measured::new(10.0, 1e-3).unwrap(),
        e(1e-6),
        e(1.0),
    )
    .unwrap();
    assert!(r.distance_in.unwrap().warning.is_none());
}

#[test]
fn monte_carlo_agrees_with_linear_propagation_with_linked_inputs() {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(s >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    };
    let sd = [1e-3, 2e-3, 1e-5];
    // inputs: m.a, m.b linked (correlation 0.8), waist_radius
    let mut r = [[0.0; 9]; 9];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[0][1] = 0.8;
    r[1][0] = 0.8;
    let mut s9 = [0.0; 9];
    s9[0] = sd[0];
    s9[1] = sd[1];
    s9[4] = sd[2];
    let p = waist_after_system_propagate(W, s9, Some(r)).unwrap();
    let want = p.radius.unwrap().output.std_dev;
    let n = 20_000_u32;
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let mut z = [0.0; 3];
        for v in &mut z {
            *v = (-2.0 * next().ln()).sqrt() * (core::f64::consts::TAU * next()).cos();
        }
        let mut x = W;
        x[0] += sd[0] * z[0];
        x[1] += sd[1] * (0.8 * z[0] + 0.6 * z[1]);
        x[4] += sd[2] * z[2];
        let v = plain_waist(x).0;
        sum += v;
        sq += v * v;
    }
    let mean = sum / f64::from(n);
    let got = (sq / f64::from(n) - mean * mean).sqrt();
    assert!((got / want - 1.0).abs() < 0.05, "{got} {want}");
}
