//! Gaussian coupling and matching: oracle replay (O, X) and q-law properties (P).
#[cfg(test)]
mod common;
use ricemath_paraxial::beam::{mode_matching_distances, mode_overlap};
use ricemath_paraxial::{
    Complex, Error, Float, Waist, propagation, system_matrix, thin_lens, waist_after_system,
};

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let cells: Vec<_> = line.split('\t').collect();
        let [function, _, input, error, oracle, scale, k, independent] = cells.as_slice() else {
            panic!("{line}")
        };
        let parse = |s: &str| T::from_f64(s.parse().unwrap());
        let args: Vec<_> = input.split(';').map(parse).collect();
        let overlap = *function == "mode_overlap";
        let result = match (*function, args.as_slice()) {
            ("mode_overlap", [a, b, c, d]) => {
                mode_overlap(Complex::new(*a, *b), Complex::new(*c, *d)).map(|v| (v, v))
            }
            ("mode_matching_distances", [a, b, c, d, e]) => {
                mode_matching_distances(*a, *b, *c, *d, *e)
            }
            _ => panic!("{line}"),
        };
        counts[usize::from(!overlap)] += 1;
        if *error != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == *error)
                    || (*error == "NoValue" && matches!(result, Err(Error::NoValue { .. }))),
                "{line}: {result:?}"
            );
            continue;
        }
        let read = |s: &str| {
            s.split(';')
                .map(|v| v.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        };
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64();
        let (o, scales, x) = (read(oracle), read(scale), read(independent));
        let (a, b) = result.unwrap();
        for ((y, o), s) in [a, b].into_iter().map(Float::to_f64).zip(o).zip(&scales) {
            assert!((y - o).abs() <= bound * s, "{line}: {y}");
        }
        if overlap {
            assert!(
                (x.first().unwrap() - a.to_f64()).abs() <= bound * scales.first().unwrap(),
                "X: {line}"
            );
            let [r, i, s, j] = args.as_slice() else {
                panic!("{line}")
            };
            let (q, p) = (Complex::new(*r, *i), Complex::new(*s, *j));
            assert!((a - mode_overlap(p, q).unwrap()).abs() <= T::EPSILON * T::from_f64(8.0));
            assert!((mode_overlap(q, q).unwrap() - T::ONE).abs() <= T::EPSILON * T::from_f64(8.0));
            assert!(a > T::ZERO && a <= T::ONE);
        } else {
            let [w1, w2, f, lam, n] = args.as_slice() else {
                panic!("{line}")
            };
            let [radius, position] = x.as_slice() else {
                panic!("{line}")
            };
            assert!((radius - w2.to_f64()).abs() <= 1e-12 * w2.to_f64() && position.abs() <= 1e-40);
            for (d1, d2) in [(a, b), (T::TWO * *f - a, T::TWO * *f - b)] {
                let m = system_matrix(&[
                    propagation(d1).unwrap(),
                    thin_lens(*f).unwrap(),
                    propagation(d2).unwrap(),
                ])
                .unwrap();
                let out = waist_after_system(m, Waist::new(*w1, T::ZERO), *lam, *n, *n).unwrap();
                let tolerance = bound * scales.iter().sum::<f64>();
                assert!(
                    (out.radius - *w2).abs().to_f64() <= tolerance
                        && out.position.abs().to_f64() <= tolerance,
                    "P: {line}: {out:?}"
                );
            }
        }
    }
    assert_eq!(counts, [20, 20]);
}
fn edges<T: Float>() {
    let (a, b) = mode_matching_distances(T::ONE, T::ONE, T::PI, T::ONE, T::ONE).unwrap();
    assert_eq!(a.to_f64().to_bits(), T::PI.to_f64().to_bits());
    assert_eq!(b.to_f64().to_bits(), T::PI.to_f64().to_bits());
    assert!(matches!(
        mode_overlap(Complex::new(T::NAN, T::ZERO), Complex::new(T::NAN, T::ZERO)),
        Err(Error::InvalidInput { name: "q1", .. })
    ));
    assert!(matches!(
        mode_matching_distances(T::ZERO, T::NAN, T::ZERO, T::ZERO, T::ZERO),
        Err(Error::InvalidInput {
            name: "waist_in",
            ..
        })
    ));
    assert!(matches!(
        mode_matching_distances(T::MAX, T::ONE, T::ONE, T::ONE, T::ONE),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn oracle_and_properties() {
    edges::<f64>();
    edges::<f32>();
    replay::<f64>(include_str!("data/mode_matching.tsv"));
    replay::<f32>(include_str!("data/mode_matching_f32.tsv"));
}
