//! Thin-lens oracle replay and two-surface properties in both float types.
#[cfg(test)]
mod common;

use ricemath_paraxial::seidel::{best_form_shape, system_seidel, thin_lens_seidel};
use ricemath_paraxial::{Error, Float, Ray, SeidelSums};

fn values<T>(s: SeidelSums<T>) -> [T; 5] {
    [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    for line in text.lines().filter(|s| !s.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = c[2].split(';').map(|v| T::from_f64(v.parse().unwrap())).collect();
        let result = if c[0] == "best_form_shape" {
            best_form_shape(a[0], a[1]).map(|v| vec![v])
        } else {
            thin_lens_seidel(a[0], a[1], a[2], a[3], a[4], a[5]).map(|s| values(s).to_vec())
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
        let i: usize = c[1].parse().unwrap();
        let actual = result.unwrap()[i].to_f64();
        let oracle: f64 = c[4].parse().unwrap();
        let scale: f64 = c[6].parse().unwrap();
        let k: f64 = c[7].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * scale;
        common::close(actual, oracle, bound, line);
        let x: f64 = c[8].parse().unwrap();
        common::close(x, oracle, 1e-6 * scale.max(1.0), line);
        if c[0] == "thin_lens_seidel" && a[4].abs() > T::ZERO {
            let [p, n, shape, y, h, lag] = *a.as_slice() else { unreachable!() };
            let bend = p / (T::TWO * (n - T::ONE));
            let s = system_seidel(
                &[bend * (shape + T::ONE), bend * (shape - T::ONE)],
                &[T::ONE, n, T::ONE], &[T::ZERO],
                Ray::new(h, h * p * (y + T::ONE) / T::TWO),
                Ray::new(T::ZERO, lag / h),
            ).unwrap();
            common::close(values(s)[i].to_f64(), oracle, bound, line);
        }
        counts[usize::from(c[0] == "best_form_shape")] += 1;
    }
    assert!(counts[0] >= 500 && counts[1] >= 20 && counts[2] >= 20);
}

#[test]
fn replay_f64() { replay::<f64>(include_str!("data/thin_lens_seidel.tsv")); }
#[test]
fn replay_f32() { replay::<f32>(include_str!("data/thin_lens_seidel_f32.tsv")); }

fn minimum<T: Float>() {
    let t = T::from_f64;
    for n in [1.4, 1.5, 1.7, 1.9] {
        for y in [-2.0, -1.0, 0.0, 1.0, 2.0] {
            let shape = best_form_shape(t(n), t(y)).unwrap();
            for p in [-2.0, 0.3] {
                let f = |x| thin_lens_seidel(t(p), t(n), x, t(y), t(0.7), t(0.2)).unwrap().spherical.abs();
                for delta in [-1.0, -0.1, 0.1, 1.0] {
                    assert!(f(shape) <= f(shape + t(delta)));
                }
            }
        }
    }
}
#[test]
fn least_absolute_spherical_for_both_power_signs() { minimum::<f64>(); minimum::<f32>(); }
