//! Thin-lens closed forms: generated replay and two-surface stationary-shape properties.
#[cfg(test)]
mod common;
use ricemath_paraxial::seidel::{best_form_shape, system_seidel, thin_lens_seidel};
use ricemath_paraxial::{Error, Float, Ray};

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let a = common::args::<T>(c[2]);
        let best = c[0] == "best_form_shape";
        let result = if best {
            best_form_shape(a[0], a[1])
        } else {
            thin_lens_seidel(a[0], a[1], a[2], a[3], a[4], a[5]).map(|s| {
                common::field(
                    c[1],
                    &[
                        ("spherical", s.spherical),
                        ("coma", s.coma),
                        ("astigmatism", s.astigmatism),
                        ("petzval", s.petzval),
                        ("distortion", s.distortion),
                    ],
                )
            })
        };
        if c[3] != "-" {
            match result {
                Err(Error::InvalidInput { name, .. }) => assert_eq!(name, c[3]),
                Err(Error::NoValue { .. }) => assert_eq!(c[3], "NoValue"),
                other => panic!("{line}: {other:?}"),
            }
            counts[2] += 1;
            continue;
        }
        let o = common::num(c[4]);
        let bound = common::num(c[7]) * common::eps::<T>() * common::num(c[6]);
        assert!(
            common::within((result.unwrap().to_f64() - o).abs(), bound),
            "{line}"
        );
        assert!(common::within(
            (common::num(c[8]) - o).abs(),
            1e-6 * common::num(c[6]).max(1.0)
        ));
        if !best {
            let [p, n, x, y, h, lag] = [a[0], a[1], a[2], a[3], a[4], a[5]];
            let d = p / (n - T::ONE);
            let s = system_seidel(
                &[(x + T::ONE) * d * T::HALF, (x - T::ONE) * d * T::HALF],
                &[T::ONE, n, T::ONE],
                &[T::ZERO],
                Ray::new(h, h * p * (T::ONE + y) * T::HALF),
                Ray::new(T::ZERO, lag / h),
            )
            .unwrap();
            let v = common::field(
                c[1],
                &[
                    ("spherical", s.spherical),
                    ("coma", s.coma),
                    ("astigmatism", s.astigmatism),
                    ("petzval", s.petzval),
                    ("distortion", s.distortion),
                ],
            );
            // Independent surface magnitudes account for cancellation at zero sums.
            let surface_bound = common::num(c[7]) * common::eps::<T>() * common::num(c[9]);
            assert!(
                common::within((v.to_f64() - o).abs(), surface_bound),
                "surface: {line}"
            );
        }
        counts[usize::from(best)] += 1;
    }
    assert_eq!(counts, [600, 124, 34]);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/thin_lens_seidel.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/thin_lens_seidel_f32.tsv"));
}

fn stationary<T: Float>() {
    let t = T::from_f64;
    let zero = thin_lens_seidel(t(1.0), t(1.5), t(2.0), t(-1.0), T::ZERO, T::ONE).unwrap();
    assert!(zero.spherical.abs() <= T::ZERO && zero.coma.abs() <= T::ZERO);
    assert!((zero.astigmatism - T::ONE).abs() <= T::ZERO);
    let axial = thin_lens_seidel(t(-1.0), t(1.5), t(2.0), t(-1.0), T::ONE, T::ZERO).unwrap();
    assert!(axial.coma.abs() <= T::ZERO && axial.astigmatism.abs() <= T::ZERO);
    for n in [1.4, 1.5, 1.9] {
        for y in [-2.0, 0.0, 2.0] {
            let x = best_form_shape(t(n), t(y)).unwrap();
            let derivative = t(2.0 * (n + 2.0) / (n * (n - 1.0).powi(2))) * x
                + t(4.0 * (n + 1.0) * y / (n * (n - 1.0)));
            assert!(derivative.abs() <= t(128.0) * T::EPSILON);
            for p in [-0.1, 0.1] {
                let left = thin_lens_seidel(t(p), t(n), x - t(0.5), t(y), t(1.0), t(0.1)).unwrap();
                let right = thin_lens_seidel(t(p), t(n), x + t(0.5), t(y), t(1.0), t(0.1)).unwrap();
                assert!((left.spherical - right.spherical).abs() <= t(128.0) * T::EPSILON);
            }
        }
    }
}
#[test]
fn prescribed_shape_is_stationary_for_either_power_sign() {
    stationary::<f64>();
    stationary::<f32>();
}
