//! SVERIF checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, none of them in
//! `tests/fixtures/`) replayed with the route tolerances of `tests/common/mod.rs`, and the
//! tests of statements of `docs/sverif/dod.md` that had no test. Ignored tests name a finding
//! of `docs/sverif/report.md`.

#[cfg(test)]
mod common;

use common::{abcd, args, complex, eps, field, matrices, matrix, num, opt, ray, waist, within};
use ricemath_paraxial::{
    Error, Float, beam_radius, cardinal_points, cavity_waist, compose, curved_interface,
    curved_mirror, determinant, divergence_half_angle, g_parameter, gouy_phase,
    gouy_phase_one_pass, mirror_spot_radii, propagation, rayleigh_range, surface_seidel,
    system_matrix, thick_lens_focal_length, thick_lens_matrix, thin_lens, thin_lens_image,
    trace_ray, transform_q, waist_after_system, waist_from_beam, wavefront_curvature,
};

use ricemath_paraxial::{Complex, Ray, RayMatrix, SeidelSums, Waist};
use ricemath_paraxial::beam::{mode_matching_distances, mode_overlap};
use ricemath_paraxial::cardinal::{matrix_from_cardinal, system_image};
use ricemath_paraxial::cavity::{round_trip_gouy, round_trip_q, round_trip_stability};
use ricemath_paraxial::gaussian::{rayleigh_range_m2, divergence_half_angle_m2,
    gouy_phase_hermite_gauss, gouy_phase_laguerre_gauss};
use ricemath_paraxial::lens::{abbe_number, partial_dispersion, axial_colour,
    achromat_powers, secondary_spectrum};
use ricemath_paraxial::matrix::{grin_medium, matrix_power, real_refract, real_transfer};
use ricemath_paraxial::seidel::{system_seidel, stop_shift_seidel, thin_lens_seidel, best_form_shape};

fn seidel_values<T: Copy>(s: SeidelSums<T>) -> [T; 5] {
    [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]
}
fn seidel_field<T: Float>(v: &str, s: SeidelSums<T>) -> T {
    field(v, &[("spherical", s.spherical), ("coma", s.coma),
        ("astigmatism", s.astigmatism), ("petzval", s.petzval), ("distortion", s.distortion)])
}
fn grouped<T: Float>(name: &str, v: &str, input: &str) -> Result<T, Error> {
    let a: Vec<Vec<T>> = input.split(';').map(|g| g.split(',').filter(|s| !s.is_empty())
        .map(|s| T::from_f64(num(s))).collect()).collect();
    let result = if name == "system_seidel" {
        system_seidel(&a[0], &a[1], &a[2], ray(&a[3]), ray(&a[4]))
    } else {
        stop_shift_seidel(SeidelSums { spherical: a[0][0], coma: a[0][1],
            astigmatism: a[0][2], petzval: a[0][3], distortion: a[0][4] }, a[1][0])
    };
    result.map(|s| seidel_field(v, s))
}

fn call<T: Float>(name: &str, v: &str, a: &[T], raw: &str) -> Result<T, Error> {
    let w = |w: ricemath_paraxial::Waist<T>| {
        field(v, &[("radius", w.radius), ("position", w.position)])
    };
    match name {
        "propagation" => propagation(a[0]).map(|m| field(v, &abcd(m))),
        "thin_lens" => thin_lens(a[0]).map(|m| field(v, &abcd(m))),
        "curved_mirror" => curved_mirror(a[0]).map(|m| field(v, &abcd(m))),
        "curved_interface" => curved_interface(a[0], a[1], a[2]).map(|m| field(v, &abcd(m))),
        "compose" => compose(matrix(&a[0..4]), matrix(&a[4..8])).map(|m| field(v, &abcd(m))),
        "system_matrix" => system_matrix(&matrices(a)).map(|m| field(v, &abcd(m))),
        "trace_ray" => trace_ray(matrix(&a[0..4]), ray(&a[4..6]))
            .map(|r| field(v, &[("height", r.height), ("slope", r.slope)])),
        "determinant" => determinant(matrix(&a[0..4])),
        "rayleigh_range" => rayleigh_range(a[0], a[1], a[2]),
        "beam_radius" => beam_radius(a[0], a[1], a[2]),
        "wavefront_curvature" => wavefront_curvature(a[0], a[1]),
        "gouy_phase" => gouy_phase(a[0], a[1]),
        "divergence_half_angle" => divergence_half_angle(a[0], a[1], a[2]),
        "waist_from_beam" => waist_from_beam(a[0], a[1], a[2], a[3]).map(w),
        "transform_q" => transform_q(matrix(&a[0..4]), complex(&a[4..6]))
            .map(|z| field(v, &[("re", z.re), ("im", z.im)])),
        "waist_after_system" => {
            waist_after_system(matrix(&a[0..4]), waist(&a[4..6]), a[6], a[7], a[8]).map(w)
        }
        "g_parameter" => g_parameter(a[0], a[1]),
        "cavity_waist" => cavity_waist(a[0], a[1], a[2], a[3]).map(w),
        "mirror_spot_radii" => mirror_spot_radii(a[0], a[1], a[2], a[3])
            .map(|(w1, w2)| field(v, &[("mirror_1", w1), ("mirror_2", w2)])),
        "gouy_phase_one_pass" => gouy_phase_one_pass(a[0], a[1], a[2]),
        "thick_lens_matrix" => {
            thick_lens_matrix(a[0], a[1], a[2], a[3], a[4]).map(|m| field(v, &abcd(m)))
        }
        "thick_lens_focal_length" => thick_lens_focal_length(a[0], a[1], a[2], a[3], a[4]),
        "thin_lens_image" => thin_lens_image(a[0], a[1]).map(|i| {
            field(
                v,
                &[("distance", i.distance), ("magnification", i.magnification)],
            )
        }),
        "cardinal_points" => cardinal_points(matrix(&a[0..4]), a[4], a[5]).map(|c| {
            field(
                v,
                &[
                    ("power", c.power),
                    ("front_focal_point", c.front_focal_point),
                    ("back_focal_point", c.back_focal_point),
                    ("front_principal_point", c.front_principal_point),
                    ("back_principal_point", c.back_principal_point),
                    ("front_nodal_point", c.front_nodal_point),
                    ("back_nodal_point", c.back_nodal_point),
                ],
            )
        }),
        "surface_seidel" => {
            surface_seidel(a[0], a[1], a[2], ray(&a[3..5]), ray(&a[5..7])).map(|s| {
                field(
                    v,
                    &[
                        ("spherical", s.spherical),
                        ("coma", s.coma),
                        ("astigmatism", s.astigmatism),
                        ("petzval", s.petzval),
                        ("distortion", s.distortion),
                    ],
                )
            })
        }
        "mode_overlap" => mode_overlap(complex(&a[..2]), complex(&a[2..4])),
        "mode_matching_distances" => mode_matching_distances(a[0], a[1], a[2], a[3], a[4])
            .map(|(x,y)| if v == "d1" {x} else {y}),
        "system_image" => system_image(matrix(&a[..4]), a[4]).map(|i|
            field(v, &[("distance", i.distance), ("magnification", i.magnification)])),
        "matrix_from_cardinal" => matrix_from_cardinal(a[0], a[1], a[2], a[3], a[4])
            .map(|m| field(v, &abcd(m))),
        "round_trip_stability" => round_trip_stability(matrix(a)),
        "round_trip_gouy" => round_trip_gouy(matrix(a)),
        "round_trip_q" => round_trip_q(matrix(a)).map(|q| if v.ends_with(".re") {q.re} else {q.im}),
        "rayleigh_range_m2" => rayleigh_range_m2(a[0], a[1], a[2], a[3]),
        "divergence_half_angle_m2" => divergence_half_angle_m2(a[0], a[1], a[2], a[3]),
        "gouy_phase_hermite_gauss" | "gouy_phase_laguerre_gauss" => {
            let parts: Vec<_> = raw.split(';').collect();
            if name == "gouy_phase_hermite_gauss" {
                gouy_phase_hermite_gauss(a[0], a[1], parts[2].parse().unwrap(), parts[3].parse().unwrap())
            } else {
                gouy_phase_laguerre_gauss(a[0], a[1], parts[2].parse().unwrap(), parts[3].parse().unwrap())
            }
        }
        "abbe_number" => abbe_number(a[0], a[1], a[2]),
        "partial_dispersion" => partial_dispersion(a[0], a[1], a[2], a[3]),
        "axial_colour" => axial_colour(a[0], a[1]),
        "achromat_powers" => achromat_powers(a[0], a[1], a[2]).map(|(x,y)| if v == "p1" {x} else {y}),
        "secondary_spectrum" => secondary_spectrum(a[0], a[1], a[2], a[3], a[4]),
        "grin_medium" => grin_medium(a[0], a[1]).map(|m| field(v, &abcd(m))),
        "matrix_power" => matrix_power(matrix(&a[..4]), raw.rsplit(';').next().unwrap().parse().unwrap())
            .map(|m| field(v, &abcd(m))),
        "real_refract" => real_refract(a[0], a[1], a[2], ray(&a[3..5])).map(|r|
            if v.ends_with("height") {r.height} else {r.slope}),
        "real_transfer" => real_transfer(a[0], ray(&a[1..3])).map(|r|
            if v == "height" {r.height} else {r.slope}),
        "thin_lens_seidel" => thin_lens_seidel(a[0], a[1], a[2], a[3], a[4], a[5])
            .map(|s| seidel_field(v, s)),
        "best_form_shape" => best_form_shape(a[0], a[1]),
        _ => panic!("unknown function {name}"),
    }
}

/// Replays the rows of one type of the generated file; returns the failures and the row count.
fn fresh<T: Float>(kind: &str, only: Option<&str>) -> (Vec<String>, usize) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let _columns = lines.next().expect("column line");
    let (mut failures, mut n) = (Vec::new(), 0);
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        // columns: type function variant args error o scale k x
        if f[0] != kind || only.is_some_and(|o| o != f[1]) {
            continue;
        }
        n += 1;

        let at = format!("{kind} {} {} {}", f[1], f[2], f[3]);
        let got = if matches!(f[1], "system_seidel" | "stop_shift_seidel") {
            grouped::<T>(f[1], f[2], f[3])
        } else {
            call::<T>(f[1], f[2], &args::<T>(f[3]), f[3])
        };
        if f[4] != "-" {
            let ok = match f[4].strip_prefix("InvalidInput:") {
                Some(name) => {
                    matches!(&got, Err(Error::InvalidInput { name: n, .. }) if *n == name)
                }
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{at}: expected {}, got {got:?}", f[4]));
            }
            continue;
        }
        let (o, bound) = (num(f[5]), num(f[7]) * eps::<T>() * num(f[6]));
        match got {
            Err(e) => failures.push(format!("{at}: expected {o:e}, got the error {e:?}")),
            Ok(y) => {
                let y = y.to_f64();
                if !within((y - o).abs(), bound) {
                    failures.push(format!(
                        "{at}: route O: got {y:e}, oracle {o:e}, bound {bound:e}"
                    ));
                }
                if let Some(x) = opt(f[8]) {
                    if !within((y - x).abs(), bound + (x - o).abs()) {
                        failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
                    }
                }
            }
        }
    }
    (failures, n)
}

fn replay_all<T: Float>(kind: &str) {
    let (failures, n) = fresh::<T>(kind, None);
    assert!(n > 300, "{kind}: only {n} rows");
    common::finish(&format!("fresh points {kind}"), &failures);
}

#[test]
fn fresh_points_f64() {
    replay_all::<f64>("f64");
}

#[test]
fn fresh_points_f32() {
    replay_all::<f32>("f32");
}

#[test]
fn fresh_points_are_not_fixture_rows() {
    let fx = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/values.tsv"
    ))
    .unwrap();
    let fx32 = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/values_f32.tsv"
    ))
    .unwrap();
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py 2"));
    for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        let hay = if f[0] == "f32" { &fx32 } else { &fx };
        let key = format!("{}\t{}\t{}\t", f[1], f[2], f[3]);
        assert!(
            !hay.contains(&key) && !hay.contains(&format!("{}\t-\t{}\t", f[1], f[3])),
            "{l}"
        );
    }
}

#[test]
fn error_variants_of_bad_inputs() {
    let nan = f64::NAN;
    assert!(matches!(
        thin_lens(0.0_f64),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(propagation(nan), Err(Error::InvalidInput { .. })));
    assert!(matches!(
        rayleigh_range(1.0_f64, 0.0, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        g_parameter(-1.0_f64, 0.5),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(thin_lens(nan), Err(Error::InvalidInput { .. })));
}

const EXTENSIONS: &[&str] = &[
    "mode_overlap", "mode_matching_distances", "system_image", "matrix_from_cardinal",
    "round_trip_stability", "round_trip_q", "round_trip_gouy", "rayleigh_range_m2",
    "divergence_half_angle_m2", "gouy_phase_hermite_gauss", "gouy_phase_laguerre_gauss",
    "abbe_number", "partial_dispersion", "axial_colour", "achromat_powers",
    "secondary_spectrum", "grin_medium", "matrix_power", "real_refract", "real_transfer",
    "system_seidel", "stop_shift_seidel", "thin_lens_seidel", "best_form_shape",
];

#[test]
fn extension_points_cover_each_function_and_are_fresh() {
    let fresh = include_str!("sverif/generated/fresh_points.tsv");
    for kind in ["f64", "f32"] {
        let suffix = if kind == "f32" { "_f32" } else { "" };
        let data: Vec<String> = ["mode_matching", "system_image", "round_trip", "m2_beam",
            "chromatic", "grin_power", "real_ray", "system_seidel", "thin_lens_seidel"]
            .iter().map(|name| std::fs::read_to_string(format!(
                "{}/tests/data/{name}{suffix}.tsv", env!("CARGO_MANIFEST_DIR")
            )).unwrap()).collect();
        for name in EXTENSIONS {
            let mut inputs = std::collections::BTreeSet::new();
            for line in fresh.lines().filter(|l| !l.starts_with('#')).skip(1) {
                let c: Vec<_> = line.split('\t').collect();
                if c[0] != kind || c[1] != *name { continue; }
                assert_eq!(c[4], "-", "valid extension input: {line}");
                inputs.insert(c[3]);
                for text in &data {
                    for old in text.lines().filter(|l| !l.starts_with('#')) {
                        let f: Vec<_> = old.split('\t').collect();
                        if f[0] != *name { continue; }
                        let old_input = if matches!(*name, "system_image" | "matrix_from_cardinal" | "grin_medium" | "matrix_power") { f[1] } else { f[2] };
                        assert_ne!(c[3], old_input, "fresh input: {line}");
                    }
                }
            }
            assert!((3..=6).contains(&inputs.len()), "{kind} {name}: {} inputs", inputs.len());
        }
    }
}
