//! Chromatic oracle replay (O, X) and thin-lens identities (P), in both precisions.
#[cfg(test)]
mod common;
use ricemath_paraxial::lens::{
    abbe_number, achromat_powers, axial_colour, partial_dispersion, secondary_spectrum,
};
use ricemath_paraxial::{Error, Float};

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 5];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let cells: Vec<_> = line.split('\t').collect();
        let [function, variant, input, error, o, _decimal, scale, k, x] = cells.as_slice() else {
            panic!("invalid row: {line}");
        };
        let a = common::args::<T>(input);
        let (i, result) = match (*function, a.as_slice()) {
            ("abbe_number", &[d, f, c]) => (0, abbe_number(d, f, c)),
            ("partial_dispersion", &[s, l, f, c]) => (1, partial_dispersion(s, l, f, c)),
            ("axial_colour", &[f, v]) => (2, axial_colour(f, v)),
            ("achromat_powers", &[p, v, w]) => (
                3,
                achromat_powers(p, v, w).map(|(a, b)| if *variant == "1" { a } else { b }),
            ),
            ("secondary_spectrum", &[f, p, v, q, w]) => (4, secondary_spectrum(f, p, v, q, w)),
            _ => panic!("unknown row: {line}"),
        };
        counts[i] += 1;
        if *error != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == *error)
                    || (*error == "NoValue" && matches!(result, Err(Error::NoValue { .. }))),
                "{line}: {result:?}"
            );
            continue;
        }
        let [o, scale, k, x] = [o, scale, k, x].map(|s| common::num(s));
        assert!(
            common::within(
                (result.unwrap().to_f64() - o).abs(),
                k * T::EPSILON.to_f64() * scale
            ),
            "{line}"
        );
        assert!(
            common::within((x - o).abs(), 1e-6 * scale.max(1.0)),
            "route X: {line}"
        );
        assert!(k >= 16.0 && scale.is_finite());
    }
    assert!(counts.iter().all(|&n| n >= 19));
}

#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/chromatic.tsv"));
    replay::<f32>(include_str!("data/chromatic_f32.tsv"));
}

fn properties<T: Float>() {
    for v in 20..95 {
        let v = T::from_f64(f64::from(v));
        let w = v + T::ONE;
        for p in [-2.0, 0.1, 3.0] {
            let p = T::from_f64(p);
            let (a, b) = achromat_powers(p, v, w).unwrap();
            let bound = 16.0 * T::EPSILON.to_f64();
            assert!(common::within(
                (a + b - p).abs().to_f64(),
                bound * (a.abs() + b.abs() + p.abs()).to_f64()
            ));
            assert!(common::within(
                (a / v + b / w).abs().to_f64(),
                bound * (a.abs() / v + b.abs() / w).to_f64()
            ));
            assert!(common::within(
                secondary_spectrum(p, T::HALF, v, T::HALF, w)
                    .unwrap()
                    .abs()
                    .to_f64(),
                0.0
            ));
            assert!(common::within(
                (axial_colour(p, v).unwrap() * v - p).abs().to_f64(),
                bound * p.abs().to_f64()
            ));
        }
    }
    assert!(matches!(
        secondary_spectrum(T::ZERO, T::NAN, T::ZERO, T::NAN, T::ZERO),
        Err(Error::InvalidInput {
            name: "focal_length",
            ..
        })
    ));
}

#[test]
fn contact_doublet_and_zero_secondary_spectrum() {
    properties::<f64>();
    properties::<f32>();
}
