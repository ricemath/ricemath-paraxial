//! System Seidel replay and stop-shift properties for both float types.
use ricemath_paraxial::seidel::{stop_shift_seidel, surface_seidel, system_seidel};
use ricemath_paraxial::{Error, Float, Ray, SeidelSums};

fn values<T>(s: SeidelSums<T>) -> [T; 5] {
    [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]
}
fn sums<T: Copy>(a: &[T]) -> SeidelSums<T> {
    SeidelSums {
        spherical: a[0],
        coma: a[1],
        astigmatism: a[2],
        petzval: a[3],
        distortion: a[4],
    }
}
fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let a: Vec<Vec<T>> = c[2]
            .split(';')
            .map(|g| {
                g.split(',')
                    .filter(|x| !x.is_empty())
                    .map(|x| T::from_f64(x.parse().unwrap()))
                    .collect()
            })
            .collect();
        let result = if c[0] == "system_seidel" {
            system_seidel(
                &a[0],
                &a[1],
                &a[2],
                Ray::new(a[3][0], a[3][1]),
                Ray::new(a[4][0], a[4][1]),
            )
        } else {
            stop_shift_seidel(sums(&a[0]), a[1][0])
        };
        if c[3] != "-" {
            match result {
                Err(Error::InvalidInput { name, .. }) => assert_eq!(name, c[3]),
                Err(Error::NoValue { .. }) => assert_eq!(c[3], "NoValue"),
                other => panic!("expected {}: {other:?}", c[3]),
            }
            counts[2] += 1;
            continue;
        }
        let fields = ["spherical", "coma", "astigmatism", "petzval", "distortion"];
        let i = fields.iter().position(|v| *v == c[1]).unwrap();
        let actual = values(result.unwrap())[i].to_f64();
        let oracle: f64 = c[4].parse().unwrap();
        let scale: f64 = c[6].parse().unwrap();
        let k: f64 = c[7].parse().unwrap();
        assert!(
            (actual - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}: {actual}"
        );
        let x: f64 = c[8].parse().unwrap();
        assert!((x - oracle).abs() <= 1e-6 * scale.max(1.0));
        counts[usize::from(c[0] == "stop_shift_seidel")] += 1;
    }
    assert_eq!(counts, [30, 150, 19]);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/system_seidel.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/system_seidel_f32.tsv"));
}

fn properties<T: Float>() {
    let t = T::from_f64;
    let marginal = Ray::new(t(1.0), t(-0.02));
    let chief = Ray::new(t(0.4), t(-0.1));
    let s = system_seidel(&[t(0.02)], &[t(1.0), t(1.5)], &[], marginal, chief).unwrap();
    let surface = surface_seidel(t(0.02), t(1.0), t(1.5), marginal, chief).unwrap();
    for (a, b) in values(s).into_iter().zip(values(surface)) {
        assert!((a - b).abs() <= T::ZERO);
    }
    for e in [-2.0, -0.5, 0.0, 0.3, 1.0] {
        let shifted = stop_shift_seidel(s, t(e)).unwrap();
        let restored = stop_shift_seidel(shifted, t(-e)).unwrap();
        let scale = values(s).into_iter().fold(T::ZERO, |a, b| a + b.abs());
        for (a, b) in values(restored).into_iter().zip(values(s)) {
            assert!((a - b).abs() <= t(128.0) * T::EPSILON * scale);
        }
    }
}
#[test]
fn single_surface_and_inverse_shift() {
    properties::<f64>();
    properties::<f32>();
}
