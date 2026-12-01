//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan. The textbook tests give the error rows from the fixture and compute the value rows by
//! the textbook form of a planned function: the hard-case rows reject them.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::{Table, abcd, field, opt};
use ricemath_paraxial::matrix::{determinant, thin_lens};
use ricemath_paraxial::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("thin_lens", |v, a| {
        thin_lens(a[0]).map(|m| field(v, &abcd(m)) * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("determinant", |_, a| {
        determinant(common::matrix(&a[0..4])).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("thin_lens", |v, a| {
        if a[0].is_nan() {
            return Ok(1.0);
        }
        thin_lens(a[0]).map(|m| field(v, &abcd(m)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("determinant", |_, a| {
        determinant(common::matrix(&a[0..4])).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

type Key = (String, String, Vec<u64>);

/// The fixture result of each row, by (function, variant, bits of the arguments).
struct Oracle {
    map: HashMap<Key, Result<f64, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, a, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("args"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&r[a])
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = match opt(&r[o]) {
                Some(x) => Ok(x),
                None => Err(r[e].clone()),
            };
            map.insert((r[f].clone(), r[v].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, variant: &str, args: &[T]) -> Result<T, Error> {
        let key = (
            function.to_string(),
            variant.to_string(),
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(T::from_f64(*x)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in &names {
        let r = common::replay::<T, _>(function, |v, a| oracle.get(function, v, a));
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 25);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 25);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// Replays `function` with the error rows of the fixture and the value rows of `textbook`.
fn replay_textbook<T: Float>(function: &str, textbook: impl Fn(&str, &[T]) -> T) {
    let oracle = Oracle::new::<T>();
    common::replay::<T, _>(function, |v, a| {
        oracle.get(function, v, a)?;
        Ok(textbook(v, a))
    });
}

/// The textbook `1 - g1 g2` of a cavity cancels for nearly flat mirrors.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_cavity_waist() {
    replay_textbook::<f64>("cavity_waist", |v, a| {
        let (l, lam) = (a[0], a[3]);
        let (g1, g2) = (1.0 - l * a[1], 1.0 - l * a[2]);
        let p = g1 * g2;
        let den = g1 + g2 - 2.0 * p;
        let w4 = (lam * l / core::f64::consts::PI).powi(2) * p * (1.0 - p) / (den * den);
        field(
            v,
            &[
                ("radius", w4.sqrt().sqrt()),
                ("position", l * g2 * (1.0 - g1) / den),
            ],
        )
    });
}

/// The textbook `acos(sqrt(g1 g2))` loses digits near 1.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_gouy_phase_of_a_cavity() {
    replay_textbook::<f64>("gouy_phase_one_pass", |_, a| {
        let (g1, g2) = (1.0 - a[0] * a[1], 1.0 - a[0] * a[2]);
        (g1 * g2).sqrt().copysign(g1).acos()
    });
}

/// The textbook `w0 sqrt(1 + (z / zR)^2)` overflows in f32.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_beam_radius() {
    replay_textbook::<f32>("beam_radius", |_, a| {
        a[0] * (1.0 + (a[2] / a[1]) * (a[2] / a[1])).sqrt()
    });
}

/// The textbook `z / (z^2 + zR^2)` overflows and underflows in f32.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_wavefront_curvature() {
    replay_textbook::<f32>("wavefront_curvature", |_, a| {
        a[1] / (a[1] * a[1] + a[0] * a[0])
    });
}

/// The textbook complex division overflows in f32 for a large q.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_q_law() {
    replay_textbook::<f32>("transform_q", |v, a| {
        let (nr, ni) = (a[0] * a[4] + a[1], a[0] * a[5]);
        let (dr, di) = (a[2] * a[4] + a[3], a[2] * a[5]);
        let den = dr * dr + di * di;
        field(
            v,
            &[
                ("re", (nr * dr + ni * di) / den),
                ("im", (ni * dr - nr * di) / den),
            ],
        )
    });
}

/// The textbook `s f / (s - f)` overflows in f32.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_thin_lens_image() {
    replay_textbook::<f32>("thin_lens_image", |v, a| {
        let (f, s) = (a[0], a[1]);
        field(
            v,
            &[
                ("distance", s * f / (s - f)),
                ("magnification", f / (f - s)),
            ],
        )
    });
}

/// The textbook `kappa^2 + b^2` overflows in f32.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_waist_from_beam() {
    replay_textbook::<f32>("waist_from_beam", |v, a| {
        let (w, kappa, lam, n) = (a[0], a[1], a[2], a[3]);
        let b = lam / (core::f32::consts::PI * n * w * w);
        let den = kappa * kappa + b * b;
        let radius = (lam * (b / den) / (core::f32::consts::PI * n)).sqrt();
        field(v, &[("radius", radius), ("position", -kappa / den)])
    });
}

/// The textbook `S_V = (Abar / A)(S_III + S_IV)` divides by 0 when `A = 0`.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_distortion() {
    replay_textbook::<f64>("surface_seidel", |v, a| {
        let (c, n, n2, h, u, hb, ub) = (a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
        let (big_a, big_ab) = (n * (h * c + u), n * (hb * c + ub));
        let up = (n * u - h * c * (n2 - n)) / n2;
        let du = up / n2 - u / n;
        let lag = n * (ub * h - u * hb);
        let s3 = -big_ab * big_ab * h * du;
        let s4 = -lag * lag * c * (1.0 / n2 - 1.0 / n);
        field(
            v,
            &[
                ("spherical", -big_a * big_a * h * du),
                ("coma", -big_a * big_ab * h * du),
                ("astigmatism", s3),
                ("petzval", s4),
                ("distortion", big_ab / big_a * (s3 + s4)),
            ],
        )
    });
}

/// The variant texts of the fixture name a field of the structured results and `-` for the
/// scalar results and the error rows.
#[test]
fn variants_parse() {
    let t = Table::read::<f64>();
    let (f, v, e) = (t.col("function"), t.col("variant"), t.col("error"));
    let scalar = [
        "determinant",
        "rayleigh_range",
        "beam_radius",
        "wavefront_curvature",
        "gouy_phase",
        "divergence_half_angle",
        "g_parameter",
        "gouy_phase_one_pass",
        "thick_lens_focal_length",
    ];
    for r in &t.rows {
        if r[e] != "-" || scalar.contains(&r[f].as_str()) {
            assert_eq!(r[v], "-", "{r:?}");
        } else {
            assert_ne!(r[v], "-", "{r:?}");
        }
    }
}
