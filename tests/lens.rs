//! Lens fixture replays (routes O and X) and independent route P properties.

#[cfg(test)]
mod common;

use ricemath_paraxial::lens::{thick_lens_focal_length, thick_lens_matrix, thin_lens_image};
use ricemath_paraxial::matrix::{curved_interface, determinant, propagation, system_matrix};
use ricemath_paraxial::{Error, Float};

fn replay<T: Float>(image_counts: (usize, usize)) {
    let r = common::replay::<T, _>("thick_lens_matrix", |v, a| {
        thick_lens_matrix(a[0], a[1], a[2], a[3], a[4]).map(|m| common::field(v, &common::abcd(m)))
    });
    assert_eq!((r.rows, r.error_rows), (48, 8));
    let r = common::replay::<T, _>("thick_lens_focal_length", |_, a| {
        thick_lens_focal_length(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (18, 10));
    let r = common::replay::<T, _>("thin_lens_image", |v, a| {
        thin_lens_image(a[0], a[1]).map(|i| {
            common::field(
                v,
                &[("distance", i.distance), ("magnification", i.magnification)],
            )
        })
    });
    assert_eq!((r.rows, r.error_rows), image_counts);
}

#[test]
fn replay_f64() {
    replay::<f64>((54, 6));
}

#[test]
fn replay_f32() {
    replay::<f32>((53, 7));
}

/// Given zero thickness, the focal length is that of a thin lens in its medium.
#[test]
fn zero_thickness_focal_length() {
    for (c1, c2, n, n0) in [(0.2_f64, -0.1, 1.5, 1.0), (-0.3, 0.1, 1.7, 1.33)] {
        let expected = 1.0 / ((n - n0) * (c1 - c2) / n0);
        let f = thick_lens_focal_length(c1, c2, 0.0, n, n0).unwrap();
        assert!((f - expected).abs() <= 1e-14 * expected.abs());
    }
}

/// Given two surfaces and propagation, their product has unit determinant and the lens matrix.
#[test]
fn thick_lens_matches_surface_product() {
    for (c1, c2, t, n, n0) in [
        (0.2_f64, -0.1, 0.05, 1.5, 1.0),
        (-0.3, 0.1, 0.02, 1.7, 1.33),
        (0.0, 0.0, 0.1, 1.5, 1.0),
    ] {
        let m = thick_lens_matrix(c1, c2, t, n, n0).unwrap();
        assert!((determinant(m).unwrap() - 1.0).abs() <= 1e-14);
        let product = system_matrix(&[
            curved_interface(c1, n0, n).unwrap(),
            propagation(t).unwrap(),
            curved_interface(c2, n, n0).unwrap(),
        ])
        .unwrap();
        let scale = common::abcd(product)
            .iter()
            .map(|(_, v)| v.abs())
            .fold(0.0_f64, f64::max);
        for ((_, actual), (_, expected)) in common::abcd(m).iter().zip(common::abcd(product)) {
            assert!((actual - expected).abs() <= 1e-14 * scale);
        }
    }
}

/// Reverse propagation swaps object and image sides: use s' as the new s, keeping f's sign.
/// Signed distances remain positive for real objects before and real images after the lens.
#[test]
fn image_of_image_is_object() {
    for (f, s) in [(0.5_f64, 1.5), (0.5, 0.2), (-0.5, 1.5), (0.5, -0.2)] {
        let image = thin_lens_image(f, s).unwrap();
        let back = thin_lens_image(f, image.distance).unwrap();
        assert!((back.distance - s).abs() <= 1e-14 * s.abs());
        assert!((back.magnification * image.magnification - 1.0).abs() <= 1e-14);
    }
}

/// At twice the focal length the image is inverted and equally distant; singular inputs fail.
#[test]
fn symmetric_image_and_errors() {
    for f in [0.5_f64, -0.5] {
        let image = thin_lens_image(f, 2.0 * f).unwrap();
        assert!(common::close(image.distance, 2.0 * f, 0.0));
        assert!(common::close(image.magnification, -1.0, 0.0));
        assert!(matches!(thin_lens_image(f, f), Err(Error::NoValue { .. })));
    }
    assert!(matches!(
        thick_lens_matrix(0.2_f64, -0.1, -0.01, 1.5, 1.0),
        Err(Error::InvalidInput {
            name: "thickness",
            ..
        })
    ));
    assert!(matches!(
        thick_lens_focal_length(0.2_f64, -0.1, -0.01, 1.5, 1.0),
        Err(Error::InvalidInput {
            name: "thickness",
            ..
        })
    ));
    assert!(matches!(
        thick_lens_focal_length(0.0_f64, 0.0, 0.01, 1.5, 1.0),
        Err(Error::NoValue { .. })
    ));
}

/// Ordinary inputs agree between precisions to relative 1e-5 for each returned field.
#[test]
fn f32_agrees_with_f64() {
    let m32 = thick_lens_matrix(0.2_f32, -0.1, 0.05, 1.5, 1.0).unwrap();
    let m64 = thick_lens_matrix(0.2_f64, -0.1, 0.05, 1.5, 1.0).unwrap();
    for ((_, actual), (_, expected)) in common::abcd(m32).iter().zip(common::abcd(m64)) {
        assert!((f64::from(*actual) - expected).abs() <= 1e-5 * expected.abs());
    }
    let f32 = thick_lens_focal_length(0.2_f32, -0.1, 0.05, 1.5, 1.0).unwrap();
    let f64 = thick_lens_focal_length(0.2_f64, -0.1, 0.05, 1.5, 1.0).unwrap();
    assert!((f64::from(f32) - f64).abs() <= 1e-5 * f64.abs());
    let i32 = thin_lens_image(0.5_f32, 1.5).unwrap();
    let i64 = thin_lens_image(0.5_f64, 1.5).unwrap();
    for (actual, expected) in [
        (i32.distance, i64.distance),
        (i32.magnification, i64.magnification),
    ] {
        assert!((f64::from(actual) - expected).abs() <= 1e-5 * expected.abs());
    }
}
