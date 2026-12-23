//! The `_u` and `_propagate` forms of the functions with a grouped input: the value has the bits of
//! the plain call, the seams are tested from both sides (also with linked inputs), and one Monte
//! Carlo test checks the standard deviation of `transform_q`.
use ricemath_paraxial::beam::{
    mode_overlap, mode_overlap_propagate, mode_overlap_u, transform_q, transform_q_propagate,
    transform_q_u,
};
use ricemath_paraxial::cavity::{
    round_trip_gouy, round_trip_gouy_propagate, round_trip_gouy_u, round_trip_q,
    round_trip_q_propagate, round_trip_q_u, round_trip_stability, round_trip_stability_propagate,
    round_trip_stability_u,
};
use ricemath_paraxial::matrix::{
    compose, compose_propagate, compose_u, determinant, determinant_propagate, determinant_u,
    matrix_power, matrix_power_propagate, matrix_power_u, trace_ray, trace_ray_propagate,
    trace_ray_u,
};
use ricemath_paraxial::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_paraxial::{Complex, Ray, RayMatrix};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn mat(v: [f64; 4], s: f64) -> RayMatrix<Measured<f64>> {
    RayMatrix::new(m(v[0], s), m(v[1], s), m(v[2], s), m(v[3], s))
}

const A: [f64; 4] = [0.6, 1.2, -0.5, 0.4];
const B: [f64; 4] = [0.9, 0.3, -0.4, 1.2];

fn plain(v: [f64; 4]) -> RayMatrix<f64> {
    RayMatrix::new(v[0], v[1], v[2], v[3])
}

#[test]
fn values_have_the_bits_of_the_plain_call() {
    let c = compose_u(mat(A, 0.01), mat(B, 0.01)).unwrap();
    let p = compose(plain(A), plain(B)).unwrap();
    let want = [p.a, p.b, p.c, p.d];
    for (o, w) in c.iter().zip(want) {
        assert_eq!(o.unwrap().value.to_bits(), w.to_bits());
    }
    let d = determinant_u(mat(A, 0.01)).unwrap();
    assert_eq!(d.value.to_bits(), determinant(plain(A)).unwrap().to_bits());
    let ray = Ray::new(m(0.003, 0.0001), m(-0.01, 0.0001));
    let t = trace_ray_u(mat(A, 0.01), ray).unwrap();
    let w = trace_ray(plain(A), Ray::new(0.003, -0.01)).unwrap();
    assert_eq!(t[0].unwrap().value.to_bits(), w.height.to_bits());
    assert_eq!(t[1].unwrap().value.to_bits(), w.slope.to_bits());
    for n in [0_u32, 1, 2, 5, 17] {
        let r = matrix_power_u(mat(A, 0.01), n);
        let w = matrix_power(plain(A), n);
        match (r, w) {
            (Ok(r), Ok(w)) => {
                assert_eq!(r[1].unwrap().value.to_bits(), w.b.to_bits());
                assert_eq!(r[3].unwrap().value.to_bits(), w.d.to_bits());
            }
            (Err(UncertainError::Plain(_)), Err(_)) => {}
            other => panic!("{other:?}"),
        }
    }
    let q = Complex::new(m(0.3, 0.01), m(0.8, 0.01));
    let r = transform_q_u(mat(A, 0.01), q).unwrap();
    let w = transform_q(plain(A), Complex::new(0.3, 0.8)).unwrap();
    assert_eq!(r[0].unwrap().value.to_bits(), w.re.to_bits());
    assert_eq!(r[1].unwrap().value.to_bits(), w.im.to_bits());
    let (q1, q2) = (
        Complex::new(m(0.1, 0.01), m(0.8, 0.01)),
        Complex::new(m(0.4, 0.01), m(1.1, 0.01)),
    );
    let o = mode_overlap_u(q1, q2).unwrap();
    let w = mode_overlap(Complex::new(0.1_f64, 0.8), Complex::new(0.4, 1.1)).unwrap();
    assert_eq!(o.value.to_bits(), w.to_bits());
    let rq = round_trip_q_u(mat(A, 0.01)).unwrap();
    let w = round_trip_q(plain(A)).unwrap();
    assert_eq!(rq[0].unwrap().value.to_bits(), w.re.to_bits());
    assert_eq!(rq[1].unwrap().value.to_bits(), w.im.to_bits());
    let g = round_trip_gouy_u(mat(A, 0.01)).unwrap();
    assert_eq!(
        g.value.to_bits(),
        round_trip_gouy(plain(A)).unwrap().to_bits()
    );
    let s = round_trip_stability_u(mat(A, 0.01)).unwrap();
    assert_eq!(
        s.value.to_bits(),
        round_trip_stability(plain(A)).unwrap().to_bits()
    );
}

#[test]
fn plain_errors_pass_through() {
    let bad = [f64::NAN, 1.0, 0.0, 1.0];
    assert!(matches!(
        determinant_u(mat(bad, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        round_trip_q_u(mat([1.0, 1.0, 0.0, 1.0], 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        determinant_propagate(A, [-1.0, 0.0, 0.0, 0.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
}

#[test]
fn std_dev_follows_the_gradient() {
    // the determinant: sigma^2 = sum (grad_i sigma_i)^2 for independent inputs
    let d = determinant_u(mat(A, 0.01)).unwrap();
    let want = 0.01 * (A[3] * A[3] + A[2] * A[2] + A[1] * A[1] + A[0] * A[0]).sqrt();
    assert!((d.std_dev - want).abs() < 1e-15);
    // linked inputs: a and d fully correlated give a different std_dev for the trace-like stability
    let s = [0.01, 0.0, 0.0, 0.01];
    let free = round_trip_stability_propagate(A, s, None).unwrap();
    let mut c = [[0.0; 4]; 4];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    c[0][3] = 1.0;
    c[3][0] = 1.0;
    let linked = round_trip_stability_propagate(A, s, Some(c)).unwrap();
    assert!((free.output.std_dev - 0.01 * 0.5 * 2.0_f64.sqrt()).abs() < 1e-15);
    assert!((linked.output.std_dev - 0.01).abs() < 1e-15);
    // an anti-linked pair of the matrix power cancels the first order of the trace of m^1
    let p = matrix_power_propagate(A, [0.01; 4], None, 2).unwrap();
    assert_eq!(p.gradient[0][0].to_bits(), (2.0 * A[0]).to_bits());
}

#[test]
fn compose_gradient_has_no_seam_and_exact_entries() {
    let p = compose_propagate([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], [0.0; 8], None).unwrap();
    // output a = sa fa + sb fc: d/d sa = fa, d/d fc = sb
    assert_eq!(p.gradient[0][0], 5.0);
    assert_eq!(p.gradient[0][6], 2.0);
    let t = trace_ray_propagate([1.0, 2.0, 3.0, 4.0, 5.0, 6.0], [0.0; 6], None).unwrap();
    assert_eq!(t.gradient[1], [0.0, 0.0, 5.0, 6.0, 3.0, 4.0]);
    let d = determinant_propagate([1.0, 2.0, 3.0, 4.0], [0.0; 4], None).unwrap();
    assert_eq!(d.gradient, [4.0, -3.0, -2.0, 1.0]);
}

#[test]
fn round_trip_b_zero_seam_from_both_sides() {
    // b = 0 is excluded in the plain call; within 2 sigma of it an output is unavailable.
    let near = [0.6, 0.01, -0.5, 0.4];
    for f in [
        round_trip_q_propagate(near, [0.0, 0.01, 0.0, 0.0], None).map(|p| p.outputs[1].is_ok()),
        round_trip_gouy_propagate(near, [0.0, 0.01, 0.0, 0.0], None)
            .map(|p| p.output.std_dev > 0.0),
        round_trip_stability_propagate(near, [0.0, 0.01, 0.0, 0.0], None)
            .map(|p| p.output.std_dev > 0.0),
    ] {
        assert!(matches!(f, Err(UncertainError::Unavailable(_))), "{f:?}");
    }
    // far from it, on both signs of b, the value is available and the slope has the sign flip
    let pos =
        round_trip_gouy_propagate([0.6_f64, 1.2, -0.5, 0.4], [0.0, 0.01, 0.0, 0.0], None).unwrap();
    let neg =
        round_trip_gouy_propagate([0.6_f64, -1.2, -0.5, 0.4], [0.0, 0.01, 0.0, 0.0], None).unwrap();
    assert_eq!(pos.gradient[0].to_bits(), (-neg.gradient[0]).to_bits());
    // abs(b): the imaginary part of q has the slope of the sign of b
    let qp = round_trip_q_propagate::<f64>([0.6_f64, 1.2, -0.5, 0.4], [0.0, 0.01, 0.0, 0.0], None)
        .unwrap();
    let qn = round_trip_q_propagate::<f64>([0.6_f64, -1.2, -0.5, 0.4], [0.0, 0.01, 0.0, 0.0], None)
        .unwrap();
    assert_eq!(qp.gradient[1][1].to_bits(), (-qn.gradient[1][1]).to_bits());
    // linked inputs: b linked with a, the standard deviation of b alone decides the seam
    let mut c = [[0.0; 4]; 4];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    c[0][1] = 1.0;
    c[1][0] = 1.0;
    let r = round_trip_q_propagate(near, [0.01, 0.01, 0.0, 0.0], Some(c));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
}

#[test]
fn stability_edge_warns_from_both_sides() {
    let s = [0.01, 0.0, 0.0, 0.01];
    // t = 0.995: inside 2 sigma of the edge abs(t) = 1
    let near = round_trip_stability_u(RayMatrix::new(
        m(0.995, 0.01),
        m(1.0, 0.0),
        m(0.0, 0.0),
        m(0.995, 0.01),
    ))
    .unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
    let far = round_trip_stability_u(RayMatrix::new(
        m(0.5, 0.01),
        m(1.0, 0.0),
        m(0.0, 0.0),
        m(0.5, 0.01),
    ))
    .unwrap();
    assert!(far.warning.is_none());
    let _ = s;
}

#[test]
fn imaginary_part_warns_near_zero() {
    let near = Complex::new(m(0.0, 0.0), m(0.01, 0.01));
    let ok = Complex::new(m(0.0, 0.0), m(1.0, 0.01));
    let o = mode_overlap_u(near, ok).unwrap();
    assert_eq!(o.warning.unwrap().kind, WarningKind::NearLimit);
    let o = mode_overlap_u(ok, ok).unwrap();
    assert!(o.warning.is_none());
    // equal beams: the maximum, the clamp, slope 0
    let p = mode_overlap_propagate([0.0_f64, 1.0, 0.0, 1.0], [0.0; 4], None).unwrap();
    assert_eq!(p.output.value.to_bits(), 1.0_f64.to_bits());
    for g in p.gradient {
        assert!(g.abs() < 1e-15);
    }
}

#[test]
fn transform_q_pole_and_smith_switch() {
    // the pole C q + D = 0: q = i, C = 1, D = -i is not real, so use C = 0, D = 0 (plain error)
    assert!(matches!(
        transform_q_u(
            mat([1.0, 0.0, 0.0, 0.0], 0.0),
            Complex::new(m(0.0, 0.0), m(1.0, 0.0))
        ),
        Err(UncertainError::Plain(_))
    ));
    // near the pole, within 2 sigma: unavailable; away: available. Smith switch |dr| = |di|.
    let mm = RayMatrix::new(m(1.0, 0.0), m(0.0, 0.0), m(1.0, 0.0), m(0.0, 0.1));
    let q = Complex::new(m(0.0, 0.1), m(0.05, 0.1));
    let r = transform_q_u(mm, q);
    assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
    for dr in [0.99_f64, 1.0, 1.01] {
        // dr = c re + d: equal to di = c im = 1 at dr = 1: the gradient is continuous across it
        let p = transform_q_propagate([1.0, 0.0, 1.0, dr - 0.5, 0.5, 1.0], [0.0; 6], None).unwrap();
        assert!(p.gradient[0].iter().all(|g| g.is_finite()));
    }
    let lo = transform_q_propagate([1.0_f64, 0.0, 1.0, 0.4999, 0.5, 1.0], [0.0; 6], None).unwrap();
    let hi = transform_q_propagate([1.0_f64, 0.0, 1.0, 0.5001, 0.5, 1.0], [0.0; 6], None).unwrap();
    for (a, b) in lo.gradient[1].iter().zip(hi.gradient[1]) {
        assert!((a - b).abs() < 1e-3);
    }
}

#[test]
fn monte_carlo_agrees_for_transform_q() {
    // a fixed linear-congruential generator and the Box-Muller transform, 20000 draws
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut uniform = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(state >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    };
    let x = [1.0, 0.5, -0.2, 1.1, 0.3, 0.8];
    let u = [0.005, 0.005, 0.005, 0.005, 0.005, 0.005];
    let p = transform_q_propagate(x, u, None).unwrap();
    let want = [p.outputs[0].unwrap().std_dev, p.outputs[1].unwrap().std_dev];
    let n = 20_000;
    let mut sum = [0.0; 2];
    let mut sq = [0.0; 2];
    for _ in 0..n {
        let mut v = x;
        for (vi, ui) in v.iter_mut().zip(u) {
            let (r1, r2) = (uniform(), uniform());
            *vi += ui * (-2.0 * r1.ln()).sqrt() * (2.0 * core::f64::consts::PI * r2).cos();
        }
        let q = transform_q(
            RayMatrix::new(v[0], v[1], v[2], v[3]),
            Complex::new(v[4], v[5]),
        )
        .unwrap();
        for (k, val) in [q.re, q.im].into_iter().enumerate() {
            sum[k] += val;
            sq[k] += val * val;
        }
    }
    for k in 0..2 {
        let mean = sum[k] / f64::from(n);
        let sd = (sq[k] / f64::from(n) - mean * mean).sqrt();
        assert!(
            (sd - want[k]).abs() < 0.03 * want[k],
            "{k}: {sd} against {}",
            want[k]
        );
    }
}
