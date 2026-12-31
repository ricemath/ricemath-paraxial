//! SVERIF checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, none of them in
//! `tests/fixtures/`) replayed with the route tolerances of `tests/common/mod.rs`, and the
//! tests of statements of `docs/sverif/dod.md` that had no test. Ignored tests name a finding
//! of `docs/sverif/report.md`.

//!
// Binding replay audit (D5, current declarations; names below omit precision suffixes):
// - C (`capi/tests/replay.rs`): no missing numerical function; all 49 replay in both
//   precisions. InvalidInput and NoValue fixture rows check field, reason, argument
//   position, preserved outputs and optional detail. Base-field probes additionally
//   cover NaN and both infinities; null probes cover all base pointer positions.
//   Success now also replays without detail. PANIC and UNKNOWN_ERROR have no generated
//   replay rows; `capi/tests/smoke.c` checks their decoding, not panic execution.
// - wasm (`wasm/tests/replay.mjs`): no missing numerical function in generic `call`;
//   all 49 in both precisions check native bits, InvalidInput and NoValue status/field.
//   Named members are sampled only for thinLens, beamRadius and realTransfer; the
//   type checker checks the remaining signatures, not numerical named-member parity.
//   NULL_POINTER, PANIC and BAD_CALL are absent from the fixture replay stream.
// - Pure Go (`go/replay_test.go` and module tests): no missing numerical function;
//   both precisions check O/X, InvalidInput names and NoValue. Reason and validation
//   order have separate property tests, not assertions on every fixture row.
// - Go cgo (`go/cgo/paraxialcgo_test.go`): no missing currently exposed numerical
//   function; all 25 replay at both precisions with O bounds and pure-Go agreement.
//   Unavailable extensions: mode_overlap, mode_matching_distances, system_image,
//   matrix_from_cardinal, round_trip_stability, round_trip_q, round_trip_gouy,
//   rayleigh_range_m2, divergence_half_angle_m2, gouy_phase_hermite_gauss,
//   gouy_phase_laguerre_gauss, abbe_number, partial_dispersion, axial_colour,
//   achromat_powers, secondary_spectrum, grin_medium, matrix_power, real_refract,
//   real_transfer, system_seidel, stop_shift_seidel, thin_lens_seidel, best_form_shape.
//   InvalidInput and NoValue replay; null, panic and unknown statuses
//   have metadata checks only, not generated failure replay.
// - Python (`python/tests/test_replay.py`) and Perl (`perl/t/10-replay.t` with
//   `perl/t/lib/Replay.pm`): no missing available numerical function. Unavailable:
//   rayleigh_range_m2, divergence_half_angle_m2, gouy_phase_hermite_gauss,
//   gouy_phase_laguerre_gauss, achromat_powers, matrix_power, system_seidel.
//   Both precisions replay InvalidInput/NoValue status and field plus success bits;
//   null-pointer, panic and unknown-error variants have no generated replay rows.
// - MATLAB (`matlab/tests/test_replay.m`): no missing available numerical function.
//   Unavailable: the same seven plus mode_overlap, mode_matching_distances,
//   system_image, matrix_from_cardinal, round_trip_stability, round_trip_q,
//   round_trip_gouy. Both precisions check success bits and InvalidInput/NoValue
//   fields, code, reason presence and unset numeric details. Null-pointer, panic,
//   unknown-error variants have no generated replay rows.
// - XLL (`excel-xll/tests/replay.c`, included by the harness): no missing registered
//   numerical function; its 35 f64 calls replay C parity. The 14 functions absent
//   from MATLAB are also unregistered here; f32 is unavailable. Core errors map to
//   Excel errors, so InvalidInput and NoValue detail distinctions are not preserved.
//   NULL_POINTER, PANIC and UNKNOWN_ERROR have no generated replay rows.
// - pyo3: unavailable on this checkout; do not grade an absent surface as a defect.
//
// D6 documentation audit (a section-heading pass is not a semantic documentation pass):
// - D6.1: no. All numerical item docs were read in src/{matrix,gaussian,beam,cavity,
//   lens,cardinal,seidel}.rs. Core units/ranges/signs are detailed, but e.g.
//   matrix_power does not state its matrix element units; abbe_number does not
//   explicitly say dimensionless. Citations live in spec/*.yaml, not every item.
// - D6.2: no. `check_fn_docs.py` passes and cargo doctests compile fenced examples,
//   but grin_medium and matrix_power have prose-only examples, which
//   rustdoc does not compile. Most examples use f64; no claim of full f32 examples.
// - D6.3: no. Float documents sealed f32/f64 support and docs/wasm.md explains
//   input rounding, but every item does not state caller-type versus f64 evaluation;
//   grin_medium's f64 libm sin/cos followed by conversion is not described there.
// - D6.4: yes. src/lib.rs conventions, src/types.rs and README units state common
//   lengths, vacuum wavelength, inverse curvature, non-reduced slope and radians;
//   gaussian item docs specify 1/e^2 intensity radii. Cavity docs explicitly require
//   vacuum wavelength / index outside index one, rather than silently changing units.
// - D6.5: yes. Waist docs and waist_from_beam/waist_after_system define negative
//   upstream positions; cardinal_points identifies input/output reference planes;
//   thin_lens_image/system_image give signed object/image conventions; cavity_waist
//   specifies mirror 1 as its reference.
// - D6.6: yes. PROVENANCE.md and spec citations disclose unread sources without
//   claiming a read locator; README states small-angle limits, seidel module docs
//   identify third order, and real_refract/real_transfer explicitly identify exact rays.
// - D6.7: no. PLAN.md and src/lib.rs retain the original 25-function wording while
//   check_specs.py and the C/wasm declarations have 49. Binding gaps listed above
//   are unavailable surface extensions, not evidence that all binding work is done.
// These documentation findings are recorded here because product docs are outside
// this row's allowed paths. No documentation defect is silently marked as passed.
//
// D7 evidence and limits: PROVENANCE.md was reread; tools/check_fixtures.py passes
// for all five manifest entries (D7.1). tools/oracle/{formulas,mirror,gen_fixtures}.py
// use mpmath/numpy without the crate; only O/S generate reference values and the
// mirror sets bounds. Their headers record versions and 60-digit O/S precision
// (150 digits for the cavity route), not independent upstream-package validation
// (D7.2). tests/common/mod.rs implements the header's O/X bounds, and C replay checks
// exact core bits, not an independent oracle route (D7.3). Replay skips and boundary
// status gaps are explicitly listed above; the full repository's property labels
// have not been recertified by this binding audit (D7.4 remains incomplete).
// Cargo.toml retains only libm and no dev-dependencies; src/lib.rs forbids unsafe,
// core code contains no allocating types, and all transcendentals use libm, including
// grin_medium's direct calls. The gate checks default/no-default host tests and the
// microcontroller build (D7.6). No fixtures, generators, dependencies or core code
// were changed by this binding audit.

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

use ricemath_paraxial::beam::{mode_matching_distances, mode_overlap};
use ricemath_paraxial::cardinal::{matrix_from_cardinal, system_image};
use ricemath_paraxial::cavity::{round_trip_gouy, round_trip_q, round_trip_stability};
use ricemath_paraxial::gaussian::{
    divergence_half_angle_m2, gouy_phase_hermite_gauss, gouy_phase_laguerre_gauss,
    rayleigh_range_m2,
};
use ricemath_paraxial::lens::{
    abbe_number, achromat_powers, axial_colour, partial_dispersion, secondary_spectrum,
};
use ricemath_paraxial::matrix::{grin_medium, matrix_power, real_refract, real_transfer};
use ricemath_paraxial::seidel::{
    best_form_shape, stop_shift_seidel, system_seidel, thin_lens_seidel,
};
use ricemath_paraxial::{Complex, Ray, RayMatrix, SeidelSums, Waist};

fn seidel_values<T: Copy>(s: SeidelSums<T>) -> [T; 5] {
    [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]
}
fn seidel_field<T: Float>(v: &str, s: SeidelSums<T>) -> T {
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
}
fn grouped<T: Float>(name: &str, v: &str, input: &str) -> Result<T, Error> {
    let a: Vec<Vec<T>> = input
        .split(';')
        .map(|g| {
            g.split(',')
                .filter(|s| !s.is_empty())
                .map(|s| T::from_f64(num(s)))
                .collect()
        })
        .collect();
    let result = if name == "system_seidel" {
        system_seidel(&a[0], &a[1], &a[2], ray(&a[3]), ray(&a[4]))
    } else {
        stop_shift_seidel(
            SeidelSums {
                spherical: a[0][0],
                coma: a[0][1],
                astigmatism: a[0][2],
                petzval: a[0][3],
                distortion: a[0][4],
            },
            a[1][0],
        )
    };
    result.map(|s| seidel_field(v, s))
}

fn call<T: Float>(name: &str, v: &str, a: &[T], raw: &str) -> Result<T, Error> {
    let w = |w: Waist<T>| field(v, &[("radius", w.radius), ("position", w.position)]);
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
        _ => call_extension(name, v, a, raw),
    }
}

fn call_extension<T: Float>(name: &str, v: &str, a: &[T], raw: &str) -> Result<T, Error> {
    match name {
        "mode_overlap" => mode_overlap(complex(&a[..2]), complex(&a[2..4])),
        "mode_matching_distances" => mode_matching_distances(a[0], a[1], a[2], a[3], a[4])
            .map(|(x, y)| if v == "d1" { x } else { y }),
        "system_image" => system_image(matrix(&a[..4]), a[4]).map(|i| {
            field(
                v,
                &[("distance", i.distance), ("magnification", i.magnification)],
            )
        }),
        "matrix_from_cardinal" => {
            matrix_from_cardinal(a[0], a[1], a[2], a[3], a[4]).map(|m| field(v, &abcd(m)))
        }
        "round_trip_stability" => round_trip_stability(matrix(a)),
        "round_trip_gouy" => round_trip_gouy(matrix(a)),
        "round_trip_q" => round_trip_q(matrix(a)).map(|q| {
            if v.rsplit('.').next() == Some("re") {
                q.re
            } else {
                q.im
            }
        }),
        "rayleigh_range_m2" => rayleigh_range_m2(a[0], a[1], a[2], a[3]),
        "divergence_half_angle_m2" => divergence_half_angle_m2(a[0], a[1], a[2], a[3]),
        "gouy_phase_hermite_gauss" | "gouy_phase_laguerre_gauss" => {
            let parts: Vec<_> = raw.split(';').collect();
            if name == "gouy_phase_hermite_gauss" {
                gouy_phase_hermite_gauss(
                    a[0],
                    a[1],
                    parts[2].parse().unwrap(),
                    parts[3].parse().unwrap(),
                )
            } else {
                gouy_phase_laguerre_gauss(
                    a[0],
                    a[1],
                    parts[2].parse().unwrap(),
                    parts[3].parse().unwrap(),
                )
            }
        }
        "abbe_number" => abbe_number(a[0], a[1], a[2]),
        "partial_dispersion" => partial_dispersion(a[0], a[1], a[2], a[3]),
        "axial_colour" => axial_colour(a[0], a[1]),
        "achromat_powers" => {
            achromat_powers(a[0], a[1], a[2]).map(|(x, y)| if v == "p1" { x } else { y })
        }
        "secondary_spectrum" => secondary_spectrum(a[0], a[1], a[2], a[3], a[4]),
        "grin_medium" => grin_medium(a[0], a[1]).map(|m| field(v, &abcd(m))),
        "matrix_power" => matrix_power(
            matrix(&a[..4]),
            raw.rsplit(';').next().unwrap().parse().unwrap(),
        )
        .map(|m| field(v, &abcd(m))),
        "real_refract" => real_refract(a[0], a[1], a[2], ray(&a[3..5])).map(|r| {
            if v.ends_with("height") {
                r.height
            } else {
                r.slope
            }
        }),
        "real_transfer" => real_transfer(a[0], ray(&a[1..3]))
            .map(|r| if v == "height" { r.height } else { r.slope }),
        "thin_lens_seidel" => {
            thin_lens_seidel(a[0], a[1], a[2], a[3], a[4], a[5]).map(|s| seidel_field(v, s))
        }
        "best_form_shape" => best_form_shape(a[0], a[1]),
        _ => panic!("unknown extension {name}"),
    }
}

/// Replays the rows of one type of the generated file; returns the failures and the row count.
fn check_fresh_value<T: Float>(
    at: &str,
    cells: &[&str],
    got: Result<T, Error>,
    failures: &mut Vec<String>,
) {
    let (o, bound) = (num(cells[0]), num(cells[2]) * eps::<T>() * num(cells[1]));
    match got {
        Err(e) => failures.push(format!("{at}: expected {o:e}, got the error {e:?}")),
        Ok(y) => {
            let y = y.to_f64();
            if !within((y - o).abs(), bound) {
                failures.push(format!(
                    "{at}: route O: got {y:e}, oracle {o:e}, bound {bound:e}"
                ));
            }
            if let Some(x) = opt(cells[3]) {
                // PLAN C8: X is a coarse textbook diagnostic; only O sets
                // the library tolerance. Reject a bad X before using its gap.
                if !within((x - o).abs(), 1e-6 * num(cells[1]).max(1.0)) {
                    failures.push(format!("{at}: X exceeds the coarse oracle bound"));
                }
                if !within((y - x).abs(), bound + (x - o).abs()) {
                    failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
                }
            }
        }
    }
}

#[test]
fn d2_19_fresh_replay_rejects_an_x_outside_the_coarse_bound() {
    let mut failures = Vec::new();
    check_fresh_value::<f64>(
        "coarse X guard",
        &["1", "1", "16", "2"],
        Ok(1.0),
        &mut failures,
    );
    assert!(
        !failures.is_empty(),
        "an arbitrary X discrepancy must not widen its own bound"
    );
}

#[test]
fn d2_19_missing_x_does_not_skip_route_o() {
    for result in [Ok(2.0), Err(Error::NoValue { reason: "probe" })] {
        let mut failures = Vec::new();
        check_fresh_value::<f64>(
            "missing X guard",
            &["1", "1", "16", "-"],
            result,
            &mut failures,
        );
        assert!(!failures.is_empty());
    }
    let mut failures = Vec::new();
    check_fresh_value::<f32>(
        "valid O only",
        &["1", "1", "16", "-"],
        Ok(1.0),
        &mut failures,
    );
    assert!(failures.is_empty());
}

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
        check_fresh_value::<T>(&at, &f[5..9], got, &mut failures);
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
    "mode_overlap",
    "mode_matching_distances",
    "system_image",
    "matrix_from_cardinal",
    "round_trip_stability",
    "round_trip_q",
    "round_trip_gouy",
    "rayleigh_range_m2",
    "divergence_half_angle_m2",
    "gouy_phase_hermite_gauss",
    "gouy_phase_laguerre_gauss",
    "abbe_number",
    "partial_dispersion",
    "axial_colour",
    "achromat_powers",
    "secondary_spectrum",
    "grin_medium",
    "matrix_power",
    "real_refract",
    "real_transfer",
    "system_seidel",
    "stop_shift_seidel",
    "thin_lens_seidel",
    "best_form_shape",
];

fn input_key(input: &str) -> Vec<Vec<u64>> {
    input
        .split(';')
        .map(|g| {
            g.split(',')
                .filter(|s| !s.is_empty())
                .map(|s| num(s).to_bits())
                .collect()
        })
        .collect()
}

fn output_count(name: &str) -> usize {
    match name {
        "matrix_from_cardinal" | "grin_medium" | "matrix_power" => 4,
        "system_seidel" | "stop_shift_seidel" | "thin_lens_seidel" => 5,
        "mode_matching_distances"
        | "system_image"
        | "round_trip_q"
        | "real_refract"
        | "real_transfer"
        | "achromat_powers" => 2,
        _ => 1,
    }
}

fn extension_data(suffix: &str) -> Vec<String> {
    [
        "mode_matching",
        "system_image",
        "round_trip",
        "m2_beam",
        "chromatic",
        "grin_power",
        "real_ray",
        "system_seidel",
        "thin_lens_seidel",
    ]
    .iter()
    .map(|name| {
        std::fs::read_to_string(format!(
            "{}/tests/data/{name}{suffix}.tsv",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    })
    .collect()
}

#[test]
fn extension_points_cover_each_function_and_are_fresh() {
    let fresh = include_str!("sverif/generated/fresh_points.tsv");
    for kind in ["f64", "f32"] {
        let suffix = if kind == "f32" { "_f32" } else { "" };
        let data = extension_data(suffix);
        for name in EXTENSIONS {
            let mut inputs = std::collections::BTreeSet::new();
            for line in fresh.lines().filter(|l| !l.starts_with('#')).skip(1) {
                let c: Vec<_> = line.split('\t').collect();
                if c[0] != kind || c[1] != *name {
                    continue;
                }
                assert_eq!(c[4], "-", "valid extension input: {line}");
                inputs.insert(input_key(c[3]));
                let components: std::collections::BTreeSet<_> = fresh
                    .lines()
                    .filter(|l| !l.starts_with('#'))
                    .skip(1)
                    .map(|l| l.split('\t').collect::<Vec<_>>())
                    .filter(|row| row[0] == kind && row[1] == *name && row[3] == c[3])
                    .map(|row| row[2])
                    .collect();
                assert_eq!(
                    components.len(),
                    output_count(name),
                    "all output fields: {line}"
                );
                for text in &data {
                    for old in text.lines().filter(|l| !l.starts_with('#')) {
                        let f: Vec<_> = old.split('\t').collect();
                        if f[0] != *name {
                            continue;
                        }
                        let old_input = if matches!(
                            *name,
                            "system_image"
                                | "matrix_from_cardinal"
                                | "grin_medium"
                                | "matrix_power"
                        ) {
                            f[1]
                        } else {
                            f[2]
                        };
                        let old_input = if *name == "matrix_power" {
                            format!("{old_input};{}", f[2])
                        } else {
                            old_input.to_owned()
                        };
                        assert_ne!(
                            input_key(c[3]),
                            input_key(&old_input),
                            "fresh input: {line}"
                        );
                    }
                }
            }
            assert!(
                (3..=6).contains(&inputs.len()),
                "{kind} {name}: {} inputs",
                inputs.len()
            );
        }
    }
}

fn near<T: Float>(a: T, b: T) {
    let scale = if b.abs() <= T::ZERO {
        1.0
    } else {
        a.abs().to_f64() + b.abs().to_f64()
    };
    assert!(
        within((a - b).abs().to_f64(), 256.0 * eps::<T>() * scale),
        "{a:?} versus {b:?}"
    );
}
fn same<T: Float>(a: T, b: T) {
    assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
}
fn matrix_near<T: Float>(a: RayMatrix<T>, b: RayMatrix<T>) {
    for ((_, a), (_, b)) in abcd(a).into_iter().zip(abcd(b)) {
        near(a, b);
    }
}
fn sums_near<T: Float>(a: SeidelSums<T>, b: SeidelSums<T>) {
    for (a, b) in seidel_values(a).into_iter().zip(seidel_values(b)) {
        near(a, b);
    }
}

// Each D4 statement has its own test; all properties run in both precisions.
macro_rules! property {
    ($name:ident, $body:expr) => {
        #[test]
        fn $name() {
            fn check<T: Float>() {
                ($body)();
            }
            check::<f64>();
            check::<f32>();
        }
    };
}

property!(d4_01_products_and_order, || {
    let p = propagation(T::from_f64(0.37)).unwrap();
    let q = propagation(T::from_f64(-0.19)).unwrap();
    let l = thin_lens(T::from_f64(0.61)).unwrap();
    matrix_near(
        compose(p, q).unwrap(),
        propagation(T::from_f64(0.18)).unwrap(),
    );
    matrix_near(system_matrix::<T>(&[]).unwrap(), RayMatrix::identity());
    matrix_near(
        compose(l, compose(p, q).unwrap()).unwrap(),
        compose(compose(l, p).unwrap(), q).unwrap(),
    );
    let r = Ray::new(T::from_f64(0.23), T::from_f64(-0.17));
    let a = trace_ray(compose(l, p).unwrap(), r).unwrap();
    let b = trace_ray(l, trace_ray(p, r).unwrap()).unwrap();
    near(a.height, b.height);
    near(a.slope, b.slope);
});
property!(d4_02_determinants, || {
    let t = T::from_f64;
    let m = curved_interface(t(-0.31), t(1.07), t(1.61)).unwrap();
    near(determinant(m).unwrap(), t(1.07) / t(1.61));
    for p in [
        propagation(t(0.37)).unwrap(),
        thin_lens(t(-0.71)).unwrap(),
        curved_mirror(t(0.29)).unwrap(),
    ] {
        near(determinant(p).unwrap(), T::ONE);
        near(
            determinant(compose(m, p).unwrap()).unwrap(),
            determinant(m).unwrap() * determinant(p).unwrap(),
        );
    }
});
property!(d4_03_focus_and_mirror, || {
    let t = T::from_f64;
    for c in [-0.37, 0.61] {
        let f = T::ONE / (T::TWO * t(c));
        let lens = thin_lens(f).unwrap();
        matrix_near(lens, curved_mirror(t(c)).unwrap());
        near(
            trace_ray(
                compose(propagation(f).unwrap(), lens).unwrap(),
                Ray::new(t(0.29), T::ZERO),
            )
            .unwrap()
            .height,
            T::ZERO,
        );
    }
});
property!(d4_04_gaussian_symmetries_and_curvature_maximum, || {
    let t = T::from_f64;
    for z in [0.23, 0.73, 1.91] {
        near(
            beam_radius(t(0.17), t(0.73), t(z)).unwrap(),
            beam_radius(t(0.17), t(0.73), t(-z)).unwrap(),
        );
        near(
            wavefront_curvature(t(0.73), t(z)).unwrap(),
            -wavefront_curvature(t(0.73), t(-z)).unwrap(),
        );
    }
    near(
        beam_radius(t(0.17), t(0.73), t(0.73)).unwrap(),
        t(0.17) * T::TWO.sqrt(),
    );
    let curvature = |z| wavefront_curvature(t(0.73), t(z)).unwrap();
    assert!(curvature(0.36) < curvature(0.72) && curvature(0.72) <= curvature(0.73));
    assert!(curvature(0.73) >= curvature(0.74) && curvature(0.74) > curvature(1.46));
});
property!(d4_05_phase_and_divergence, || {
    let t = T::from_f64;
    let mut last = -T::PI;
    for z in [-1e8, -2.7, -0.73, 0., 0.73, 2.7, 1e8] {
        let phase = gouy_phase(t(0.73), t(z)).unwrap();
        near(phase, -gouy_phase(t(0.73), t(-z)).unwrap());
        assert!(phase >= last);
        last = phase;
    }
    near(gouy_phase(t(0.73), t(0.73)).unwrap(), T::PI / t(4.));
    assert!(
        (gouy_phase(t(0.73), t(1e8)).unwrap() - T::PI * T::HALF)
            .abs()
            .to_f64()
            <= 0.73 / 1e8 + 4.0 * eps::<T>()
    );
    near(
        divergence_half_angle(t(0.00037), t(7.1e-7), t(1.13)).unwrap()
            * rayleigh_range(t(0.00037), t(7.1e-7), t(1.13)).unwrap(),
        t(0.00037),
    );
});
property!(d4_06_reconstruct_waist, || {
    let t = T::from_f64;
    let (w, lam, n) = (t(0.00037), t(7.1e-7), t(1.13));
    let zr = rayleigh_range(w, lam, n).unwrap();
    for z in [-0.91, 0., 0.43] {
        let z = t(z);
        let out = waist_from_beam(
            beam_radius(w, zr, z).unwrap(),
            wavefront_curvature(zr, z).unwrap(),
            lam,
            n,
        )
        .unwrap();
        near(out.radius, w);
        near(out.position, -z);
    }
});
property!(d4_07_q_composition, || {
    let t = T::from_f64;
    let q = Complex::new(t(-0.31), t(0.73));
    let id = transform_q(RayMatrix::identity(), q).unwrap();
    near(id.re, q.re);
    near(id.im, q.im);
    let p = propagation(t(0.29)).unwrap();
    let m = curved_interface(t(0.37), t(1.07), t(1.63)).unwrap();
    let a = transform_q(p, q).unwrap();
    near(a.re, q.re + t(0.29));
    near(a.im, q.im);
    let a = transform_q(compose(m, p).unwrap(), q).unwrap();
    let b = transform_q(m, transform_q(p, q).unwrap()).unwrap();
    near(a.re, b.re);
    near(a.im, b.im);
});
property!(d4_08_lens_at_waist, || {
    let t = T::from_f64;
    let (w, lam) = (t(0.00037), t(7.1e-7));
    let f = rayleigh_range(w, lam, T::ONE).unwrap();
    let m = thin_lens(f).unwrap();
    let out = waist_after_system(m, Waist::new(w, T::ZERO), lam, T::ONE, T::ONE).unwrap();
    near(out.position, f * T::HALF);
    let q = transform_q(m, Complex::new(T::ZERO, f)).unwrap();
    near(out.position, -q.re);
    near(out.radius, (lam * q.im / T::PI).sqrt());
});
property!(d4_09_cavity_exchange, || {
    let t = T::from_f64;
    for (c, d) in [(0.23, 0.41), (1.31, 1.57)] {
        let w = cavity_waist(T::ONE, t(c), t(d), t(7.1e-7)).unwrap();
        let v = cavity_waist(T::ONE, t(d), t(c), t(7.1e-7)).unwrap();
        near(w.radius, v.radius);
        near(v.position, T::ONE - w.position);
        let (a, b) = mirror_spot_radii(T::ONE, t(c), t(d), t(7.1e-7)).unwrap();
        let (x, y) = mirror_spot_radii(T::ONE, t(d), t(c), t(7.1e-7)).unwrap();
        near(a, y);
        near(b, x);
        let w = cavity_waist(T::ONE, t(c), t(c), t(7.1e-7)).unwrap();
        near(w.position, T::HALF);
        let (a, b) = mirror_spot_radii(T::ONE, t(c), t(c), t(7.1e-7)).unwrap();
        near(a, b);
    }
});
property!(d4_10_confocal_limit, || {
    let t = T::from_f64;
    for c in [1., 0.999, 1.001] {
        let w = cavity_waist(T::ONE, t(c), t(c), t(7.1e-7)).unwrap();
        near(w.position, T::HALF);
        let limit = (t(7.1e-7) / (T::TWO * T::PI)).sqrt();
        assert!((w.radius / limit - T::ONE).abs().to_f64() <= (c - 1.0).abs() + 256.0 * eps::<T>());
        if c.to_bits() == 1_f64.to_bits() {
            near(w.radius, (t(7.1e-7) / (T::TWO * T::PI)).sqrt());
            near(
                gouy_phase_one_pass(T::ONE, t(c), t(c)).unwrap(),
                T::PI * T::HALF,
            );
        }
    }
});
property!(d4_11_thick_lens_reduction, || {
    let t = T::from_f64;
    for (c, d) in [(0.37, -0.61), (-0.29, 0.43)] {
        let m = thick_lens_matrix(t(c), t(d), T::ZERO, t(1.53), T::ONE).unwrap();
        matrix_near(
            m,
            thin_lens(T::ONE / ((t(1.53) - T::ONE) * (t(c) - t(d)))).unwrap(),
        );
        let m = thick_lens_matrix(t(c), t(d), t(0.13), t(1.53), T::ONE).unwrap();
        near(determinant(m).unwrap(), T::ONE);
    }
});
property!(d4_12_image_reversibility, || {
    let t = T::from_f64;
    for f in [-0.73, 0.41] {
        for s in [-1.31, 0.19, 2.17] {
            let i = thin_lens_image(t(f), t(s)).unwrap();
            near(thin_lens_image(t(f), i.distance).unwrap().distance, t(s));
        }
        let i = thin_lens_image(t(f), t(2. * f)).unwrap();
        near(i.distance, t(2. * f));
        near(i.magnification, -T::ONE);
    }
});
property!(d4_13_cardinal_rays_and_reference, || {
    let t = T::from_f64;
    let f = t(0.73);
    let m = thin_lens(f).unwrap();
    let c = cardinal_points(m, T::ONE, T::ONE).unwrap();
    near(c.front_principal_point, T::ZERO);
    near(c.back_principal_point, T::ZERO);
    near(c.front_focal_point, -f);
    near(c.back_focal_point, f);
    near(c.front_nodal_point, c.front_principal_point);
    near(c.back_nodal_point, c.back_principal_point);
    let r = trace_ray(
        compose(m, propagation(-c.front_focal_point).unwrap()).unwrap(),
        Ray::new(T::ZERO, t(0.17)),
    )
    .unwrap();
    near(r.slope, T::ZERO);
    let shifted = cardinal_points(
        compose(m, propagation(t(-0.31)).unwrap()).unwrap(),
        T::ONE,
        T::ONE,
    )
    .unwrap();
    near(shifted.front_focal_point, c.front_focal_point - t(0.31));
    near(
        shifted.front_principal_point,
        c.front_principal_point - t(0.31),
    );
});
property!(d4_14_surface_seidel_identities, || {
    let t = T::from_f64;
    let marginal = Ray::new(t(0.37), t(-0.017));
    let chief = Ray::new(t(0.11), t(0.031));
    let zero = surface_seidel(t(0.23), t(1.37), t(1.37), marginal, chief).unwrap();
    for v in seidel_values(zero) {
        near(v, T::ZERO);
    }
    near(
        surface_seidel(T::ZERO, T::ONE, t(1.53), marginal, chief)
            .unwrap()
            .petzval,
        T::ZERO,
    );
    let central = surface_seidel(
        t(0.23),
        T::ONE,
        t(1.53),
        marginal,
        Ray::new(T::ZERO, T::ZERO),
    )
    .unwrap();
    near(central.coma, T::ZERO);
    near(central.astigmatism, T::ZERO);
    near(central.distortion, T::ZERO);
    let s = surface_seidel(t(0.23), T::ONE, t(1.53), marginal, chief).unwrap();
    let e = (chief.slope + t(0.23) * chief.height) / (marginal.slope + t(0.23) * marginal.height);
    near(s.coma, e * s.spherical);
    near(s.astigmatism, e * e * s.spherical);
});
property!(d4_15_overlap_and_matching, || {
    let t = T::from_f64;
    for (q, p) in [
        (
            Complex::new(t(-0.37), t(0.61)),
            Complex::new(t(0.23), t(1.17)),
        ),
        (
            Complex::new(T::ZERO, t(1e-30)),
            Complex::new(t(1e30), t(1e-30)),
        ),
    ] {
        let o = mode_overlap(q, p).unwrap();
        near(o, mode_overlap(p, q).unwrap());
        assert!(o >= T::ZERO && o <= T::ONE + T::EPSILON * t(8.));
        near(mode_overlap(q, q).unwrap(), T::ONE);
    }
    let (w, v, f, lam) = (t(0.00023), t(0.00017), t(3.7), t(7.3e-7));
    let (a, b) = mode_matching_distances(w, v, f, lam, T::ONE).unwrap();
    for (a, b) in [(a, b), (T::TWO * f - a, T::TWO * f - b)] {
        let m = system_matrix(&[
            propagation(a).unwrap(),
            thin_lens(f).unwrap(),
            propagation(b).unwrap(),
        ])
        .unwrap();
        let q = transform_q(
            m,
            Complex::new(T::ZERO, rayleigh_range(w, lam, T::ONE).unwrap()),
        )
        .unwrap();
        near(q.re, T::ZERO);
        near(q.im, rayleigh_range(v, lam, T::ONE).unwrap());
    }
});
property!(d4_16_system_image_and_inverse_cardinal, || {
    let t = T::from_f64;
    for p in [-0.71, 0.37] {
        for s in [-1.13, 0.29, 3.17] {
            let a = system_image(thin_lens(T::ONE / t(p)).unwrap(), t(s)).unwrap();
            let b = thin_lens_image(T::ONE / t(p), t(s)).unwrap();
            near(a.distance, b.distance);
            near(a.magnification, b.magnification);
        }
        let m = matrix_from_cardinal(t(p), t(-0.13), t(0.21), t(1.07), t(1.43)).unwrap();
        let c = cardinal_points(m, t(1.07), t(1.43)).unwrap();
        near(c.power, t(p));
        near(c.front_principal_point, t(-0.13));
        near(c.back_principal_point, t(0.21));
        near(determinant(m).unwrap(), t(1.07) / t(1.43));
    }
});
property!(d4_17_round_trip_fixed_point_and_cavity, || {
    let t = T::from_f64;
    for (c, d) in [(0.23, 0.41), (1.31, 1.57)] {
        let p = propagation(T::ONE).unwrap();
        let m = system_matrix(&[
            p,
            curved_mirror(t(d)).unwrap(),
            p,
            curved_mirror(t(c)).unwrap(),
        ])
        .unwrap();
        near(determinant(m).unwrap(), T::ONE);
        let q = round_trip_q(m).unwrap();
        let v = transform_q(m, q).unwrap();
        near(q.re, v.re);
        near(q.im, v.im);
        let w = cavity_waist(T::ONE, t(c), t(d), T::ONE).unwrap();
        near(q.re, -w.position);
        near(q.im, T::PI * w.radius * w.radius);
        near(
            round_trip_gouy(m).unwrap(),
            T::TWO * gouy_phase_one_pass(T::ONE, t(c), t(d)).unwrap(),
        );
    }
});
property!(d4_18_mode_reductions_and_orders, || {
    let t = T::from_f64;
    for w in [0.00037, 1e-17, 1e9] {
        same(
            rayleigh_range_m2(t(w), t(7.1e-7), t(1.13), T::ONE).unwrap(),
            rayleigh_range(t(w), t(7.1e-7), t(1.13)).unwrap(),
        );
        same(
            divergence_half_angle_m2(t(w), t(7.1e-7), t(1.13), T::ONE).unwrap(),
            divergence_half_angle(t(w), t(7.1e-7), t(1.13)).unwrap(),
        );
    }
    for z in [-1e17, -0.37, -0., 0., 0.61, 1e17] {
        let phase = gouy_phase(t(0.73), t(z)).unwrap();
        same(
            gouy_phase_hermite_gauss(t(0.73), t(z), 0, 0).unwrap(),
            phase,
        );
        same(
            gouy_phase_laguerre_gauss(t(0.73), t(z), 0, 0).unwrap(),
            phase,
        );
        for (p, l) in [(3, -7), (0, i32::MIN)] {
            same(
                gouy_phase_laguerre_gauss(t(0.73), t(z), p, l).unwrap(),
                gouy_phase_hermite_gauss(t(0.73), t(z), 2 * p, l.unsigned_abs()).unwrap(),
            );
        }
        same(
            gouy_phase_hermite_gauss(t(0.73), t(z), u32::MAX, u32::MAX).unwrap(),
            t(8_589_934_591.) * phase,
        );
        same(
            gouy_phase_laguerre_gauss(t(0.73), t(z), u32::MAX, i32::MIN).unwrap(),
            t(10_737_418_239.) * phase,
        );
    }
});
property!(d4_19_chromatic_identities, || {
    let t = T::from_f64;
    for p in [-0.73, 0.37] {
        let (v, w) = (t(67.), t(29.));
        let (a, b) = achromat_powers(t(p), v, w).unwrap();
        near(a + b, t(p));
        near(a / v + b / w, T::ZERO);
        near(
            secondary_spectrum(t(p), t(0.31), v, t(0.31), w).unwrap(),
            T::ZERO,
        );
        near(axial_colour(t(p), v).unwrap() * v, t(p));
    }
    let (d, f, c, s, l) = (t(1.43), t(1.49), t(1.41), t(1.46), t(1.42));
    near(abbe_number(d, f, c).unwrap() * (f - c), d - T::ONE);
    near(partial_dispersion(s, l, f, c).unwrap() * (f - c), s - l);
});
property!(d4_20_grin_and_power_identities, || {
    let t = T::from_f64;
    for l in [-0.27, 0., 0.41] {
        for g in [0., 1e-7, 0.73] {
            let m = grin_medium(t(l), t(g)).unwrap();
            near(determinant(m).unwrap(), T::ONE);
            matrix_near(
                compose(m, grin_medium(t(0.19), t(g)).unwrap()).unwrap(),
                grin_medium(t(l) + t(0.19), t(g)).unwrap(),
            );
            matrix_near(
                matrix_power(m, 7).unwrap(),
                compose(matrix_power(m, 3).unwrap(), matrix_power(m, 4).unwrap()).unwrap(),
            );
            for ((_, a), (_, b)) in abcd(matrix_power(m, 1).unwrap()).into_iter().zip(abcd(m)) {
                same(a, b);
            }
        }
        for ((_, a), (_, b)) in abcd(grin_medium(t(l), T::ZERO).unwrap())
            .into_iter()
            .zip(abcd(propagation(t(l)).unwrap()))
        {
            same(a, b);
        }
    }
});
property!(d4_21_real_ray_limits_and_reversal, || {
    let t = T::from_f64;
    for c in [-0.31, 0.47] {
        let m = curved_interface(t(c), t(1.07), t(1.63)).unwrap();
        let mut previous = f64::INFINITY;
        for scale in [0.1, 0.01, 0.001] {
            let r = Ray::new(t(0.37 * scale), t(-0.17 * scale));
            let exact = real_refract(t(c), t(1.07), t(1.63), r).unwrap();
            let paraxial = trace_ray(m, r).unwrap();
            let error = (exact.slope - paraxial.slope).abs().to_f64() / scale;
            assert!(error < previous);
            previous = error;
        }
        let r = Ray::new(t(0.19), t(-0.13));
        let a = real_refract(t(c), t(1.07), t(1.63), r).unwrap();
        let b = real_refract(t(-c), t(1.63), t(1.07), Ray::new(a.height, -a.slope)).unwrap();
        near(b.height, r.height);
        near(b.slope, -r.slope);
        let back = real_transfer(t(-0.73), real_transfer(t(0.73), r).unwrap()).unwrap();
        near(back.height, r.height);
        same(back.slope, r.slope);
    }
    let sin = |x: T| x / (T::ONE + x * x).sqrt();
    let slope = t(0.37);
    let r = real_refract(T::ZERO, t(1.07), t(1.63), Ray::new(t(0.19), slope)).unwrap();
    near(t(1.63) * sin(r.slope), t(1.07) * sin(slope));
    near(r.height, t(0.19));
});
property!(d4_22_system_seidel_and_inverse_shift, || {
    let t = T::from_f64;
    let r = Ray::new(t(0.37), t(-0.017));
    let chief = Ray::new(t(-0.11), t(0.031));
    let s = system_seidel(&[t(0.23)], &[t(1.07), t(1.63)], &[], r, chief).unwrap();
    sums_near(
        s,
        surface_seidel(t(0.23), t(1.07), t(1.63), r, chief).unwrap(),
    );
    for v in seidel_values(system_seidel(&[], &[T::ONE], &[], r, chief).unwrap()) {
        near(v, T::ZERO);
    }
    for e in [-1.37, 0.29] {
        sums_near(
            s,
            stop_shift_seidel(stop_shift_seidel(s, t(e)).unwrap(), t(-e)).unwrap(),
        );
    }
    let a = curved_interface(t(0.23), t(1.07), t(1.63)).unwrap();
    let r2 = trace_ray(propagation(t(-0.19)).unwrap(), trace_ray(a, r).unwrap()).unwrap();
    let c2 = trace_ray(propagation(t(-0.19)).unwrap(), trace_ray(a, chief).unwrap()).unwrap();
    let second = surface_seidel(t(-0.31), t(1.63), T::ONE, r2, c2).unwrap();
    let total = system_seidel(
        &[t(0.23), t(-0.31)],
        &[t(1.07), t(1.63), T::ONE],
        &[t(-0.19)],
        r,
        chief,
    )
    .unwrap();
    for ((a, b), v) in seidel_values(s)
        .into_iter()
        .zip(seidel_values(second))
        .zip(seidel_values(total))
    {
        near(a + b, v);
    }
});
property!(d4_23_thin_lens_surface_sum_and_stationarity, || {
    let t = T::from_f64;
    for power in [-0.17, 0.17] {
        let (p, n, y, h, lag) = (t(power), t(1.57), t(-0.41), t(0.61), t(-0.13));
        let x = best_form_shape(n, y).unwrap();
        let derivative = T::TWO * (n + t(2.)) / (n * (n - T::ONE) * (n - T::ONE)) * x
            + t(4.) * (n + T::ONE) / (n * (n - T::ONE)) * y;
        near(derivative, T::ZERO);
        let value = |x| thin_lens_seidel(p, n, x, y, h, lag).unwrap();
        let s = value(x);
        near(s.distortion, T::ZERO);
        near(value(x - t(0.37)).spherical, value(x + t(0.37)).spherical);
        let factor = p / (T::TWO * (n - T::ONE));
        let c1 = (x + T::ONE) * factor;
        let c2 = (x - T::ONE) * factor;
        let a = Ray::new(h, h * p * (T::ONE + y) * T::HALF);
        let b = Ray::new(T::ZERO, lag / h);
        let first = surface_seidel(c1, T::ONE, n, a, b).unwrap();
        let m = curved_interface(c1, T::ONE, n).unwrap();
        let second = surface_seidel(
            c2,
            n,
            T::ONE,
            trace_ray(m, a).unwrap(),
            trace_ray(m, b).unwrap(),
        )
        .unwrap();
        let total = system_seidel(&[c1, c2], &[T::ONE, n, T::ONE], &[T::ZERO], a, b).unwrap();
        for (((o, v), a), b) in seidel_values(s)
            .into_iter()
            .zip(seidel_values(total))
            .zip(seidel_values(first))
            .zip(seidel_values(second))
        {
            let scale = o.abs() + a.abs() + b.abs();
            assert!((o - v).abs() <= t(128.) * T::EPSILON * scale);
        }
    }
});

// Each entry names every floating input field in signature order. Repeated names are
// structured arguments; discrete orders/exponents are preserved in the raw input.
const FIELD_PROBES: &[(&str, &str, &str, &str)] = &[
    ("propagation", "b", "0.3", "distance"),
    ("thin_lens", "c", "0.7", "focal_length"),
    ("curved_mirror", "c", "0.2", "curvature"),
    (
        "curved_interface",
        "c",
        "0.2;1.1;1.6",
        "curvature index_before index_after",
    ),
    (
        "compose",
        "a",
        "1;0.2;-0.3;0.94;1;0.1;-0.2;0.98",
        "second second second second first first first first",
    ),
    (
        "system_matrix",
        "a",
        "1;0.2;-0.3;0.94;1;0.1;-0.2;0.98",
        "elements elements elements elements elements elements elements elements",
    ),
    (
        "trace_ray",
        "height",
        "1;0.2;-0.3;0.94;0.1;0.02",
        "m m m m ray ray",
    ),
    ("determinant", "value", "1;0.2;-0.3;0.94", "m m m m"),
    (
        "rayleigh_range",
        "value",
        "0.001;0.000001;1.2",
        "waist_radius wavelength index",
    ),
    (
        "beam_radius",
        "value",
        "0.001;0.7;0.2",
        "waist_radius rayleigh_range z",
    ),
    (
        "wavefront_curvature",
        "value",
        "0.7;0.2",
        "rayleigh_range z",
    ),
    ("gouy_phase", "value", "0.7;0.2", "rayleigh_range z"),
    (
        "divergence_half_angle",
        "value",
        "0.001;0.000001;1.2",
        "waist_radius wavelength index",
    ),
    (
        "waist_from_beam",
        "radius",
        "0.001;0.2;0.000001;1.2",
        "beam_radius curvature wavelength index",
    ),
    (
        "transform_q",
        "re",
        "1;0.2;-0.3;0.94;0.1;0.7",
        "m m m m q q",
    ),
    (
        "waist_after_system",
        "radius",
        "1;0.2;-0.3;0.94;0.001;0.2;0.000001;1.1;1.6",
        "m m m m waist waist wavelength index_in index_out",
    ),
    ("g_parameter", "value", "1.3;0.2", "length curvature"),
    (
        "cavity_waist",
        "radius",
        "1.3;0.2;0.3;0.000001",
        "length curvature_1 curvature_2 wavelength",
    ),
    (
        "mirror_spot_radii",
        "mirror_1",
        "1.3;0.2;0.3;0.000001",
        "length curvature_1 curvature_2 wavelength",
    ),
    (
        "gouy_phase_one_pass",
        "value",
        "1.3;0.2;0.3",
        "length curvature_1 curvature_2",
    ),
    (
        "thick_lens_matrix",
        "a",
        "0.2;-0.3;0.1;1.6;1.1",
        "curvature_1 curvature_2 thickness lens_index medium_index",
    ),
    (
        "thick_lens_focal_length",
        "value",
        "0.2;-0.3;0.1;1.6;1.1",
        "curvature_1 curvature_2 thickness lens_index medium_index",
    ),
    (
        "thin_lens_image",
        "distance",
        "0.7;1.3",
        "focal_length object_distance",
    ),
    (
        "cardinal_points",
        "power",
        "1;0.2;-0.3;0.94;1.1;1.6",
        "m m m m index_in index_out",
    ),
    (
        "surface_seidel",
        "distortion",
        "0.2;1.1;1.6;0.1;0.02;0.03;-0.01",
        "curvature index_before index_after marginal marginal chief chief",
    ),
    ("mode_overlap", "value", "0.2;0.7;-0.3;0.9", "q1 q1 q2 q2"),
    (
        "mode_matching_distances",
        "d1",
        "0.001;0.002;10;0.000001;1.2",
        "waist_in waist_out focal_length wavelength index",
    ),
    (
        "system_image",
        "distance",
        "1;0.2;-0.3;0.94;0.7",
        "m m m m object_distance",
    ),
    (
        "matrix_from_cardinal",
        "a",
        "0.7;0.2;-0.3;1.1;1.6",
        "power front_principal_point back_principal_point index_in index_out",
    ),
    (
        "round_trip_stability",
        "value",
        "0.2;0.7;-1.3714285714285714;0.2",
        "m m m m",
    ),
    (
        "round_trip_q",
        "re",
        "0.2;0.7;-1.3714285714285714;0.2",
        "m m m m",
    ),
    (
        "round_trip_gouy",
        "value",
        "0.2;0.7;-1.3714285714285714;0.2",
        "m m m m",
    ),
    (
        "rayleigh_range_m2",
        "value",
        "0.001;0.000001;1.2;1.7",
        "waist_radius wavelength index m2",
    ),
    (
        "divergence_half_angle_m2",
        "value",
        "0.001;0.000001;1.2;1.7",
        "waist_radius wavelength index m2",
    ),
    (
        "gouy_phase_hermite_gauss",
        "value",
        "0.7;0.2;2;3",
        "rayleigh_range z",
    ),
    (
        "gouy_phase_laguerre_gauss",
        "value",
        "0.7;0.2;2;-3",
        "rayleigh_range z",
    ),
    (
        "abbe_number",
        "value",
        "1.6;1.7;1.5",
        "index_d index_f index_c",
    ),
    (
        "partial_dispersion",
        "value",
        "1.6;1.5;1.7;1.4",
        "index_short index_long index_f index_c",
    ),
    ("axial_colour", "value", "0.7;60", "focal_length abbe"),
    ("achromat_powers", "p1", "0.7;60;30", "power abbe_1 abbe_2"),
    (
        "secondary_spectrum",
        "value",
        "0.7;0.2;60;0.3;30",
        "focal_length partial_1 abbe_1 partial_2 abbe_2",
    ),
    ("grin_medium", "a", "0.3;0.7", "length gradient"),
    ("matrix_power", "a", "1;0.2;-0.3;0.94;3", "m m m m"),
    (
        "real_refract",
        "height",
        "0.2;1.1;1.6;0.1;0.02",
        "curvature index_before index_after ray ray",
    ),
    (
        "real_transfer",
        "height",
        "0.3;0.1;0.02",
        "distance ray ray",
    ),
    (
        "system_seidel",
        "distortion",
        "0.2,-0.3;1.1,1.6,1.2;0.1;0.1,0.02;0.03,-0.01",
        "curvatures curvatures indices indices indices gaps marginal marginal chief chief",
    ),
    (
        "stop_shift_seidel",
        "distortion",
        "0.1,0.2,0.3,0.4,0.5;0.2",
        "sums sums sums sums sums e",
    ),
    (
        "thin_lens_seidel",
        "distortion",
        "0.7;1.6;0.2;0.3;0.1;0.02",
        "power lens_index shape position height lagrange",
    ),
    ("best_form_shape", "value", "1.6;0.2", "lens_index position"),
];

fn probe<T: Float>(case: &(&str, &str, &str, &str), changes: &[(usize, T)]) -> Result<T, Error> {
    let mut at = 0;
    let raw = case
        .2
        .split(';')
        .map(|group| {
            group
                .split(',')
                .map(|s| {
                    let value = changes
                        .iter()
                        .find(|(i, _)| *i == at)
                        .map_or_else(|| s.to_owned(), |(_, v)| v.to_f64().to_string());
                    at += 1;
                    value
                })
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect::<Vec<_>>()
        .join(";");
    if matches!(case.0, "system_seidel" | "stop_shift_seidel") {
        grouped(case.0, case.1, &raw)
    } else {
        call(case.0, case.1, &args(&raw), &raw)
    }
}

fn invalid_named<T: core::fmt::Debug + Copy>(got: Result<T, Error>, expected: &str, context: &str) {
    // The system-Seidel spec explicitly classifies nonfinite input sums as NoValue.
    if expected == "sums" {
        assert!(
            matches!(got, Err(Error::NoValue { .. })),
            "{context}: {got:?}"
        );
    } else {
        assert!(
            matches!(got, Err(Error::InvalidInput { name, .. }) if name == expected),
            "{context}: expected {expected}, got {got:?}"
        );
    }
}

fn nonfinite_fields<T: Float>() {
    assert_eq!(FIELD_PROBES.len(), 49);
    for case in FIELD_PROBES {
        assert!(probe::<T>(case, &[]).is_ok(), "valid baseline {}", case.0);
        for (i, name) in case.3.split_whitespace().enumerate() {
            for bad in [T::NAN, T::INFINITY, T::NEG_INFINITY] {
                invalid_named(
                    probe(case, &[(i, bad)]),
                    name,
                    &format!("{} field {i} {bad:?}", case.0),
                );
            }
        }
    }
}

#[test]
fn d3_17_nonfinite_every_field_both_types() {
    nonfinite_fields::<f64>();
    nonfinite_fields::<f32>();
}

fn validation_order<T: Float>() {
    for case in FIELD_PROBES {
        let names: Vec<_> = case.3.split_whitespace().collect();
        for i in 0..names.len() {
            for j in i + 1..names.len() {
                invalid_named(
                    probe(case, &[(i, T::NAN), (j, T::INFINITY)]),
                    names[i],
                    case.0,
                );
            }
        }
    }
    // A valid early input may overflow during arithmetic; a later invalid input wins.
    invalid_named(
        beam_radius(T::MAX, T::ONE, T::NAN),
        "z",
        "beam overflow before validation",
    );
    invalid_named(
        thin_lens_image(T::from_f64(1e-40), T::NAN),
        "object_distance",
        "image validation",
    );
}

#[test]
fn d3_18_validation_precedes_arithmetic_both_types() {
    validation_order::<f64>();
    validation_order::<f32>();
}

#[test]
fn d3_20_f32_textbook_overflow_has_fresh_oracle_rows() {
    let cases: &[(&str, &[f64])] = &[
        ("beam_radius", &[0.0023, 0.7, 1e23]),
        ("wavefront_curvature", &[1e23, 1e23]),
        ("transform_q", &[1.0, 0.0, -0.4, 1.0, 1e23, 1e23]),
        ("thin_lens_image", &[1e13, 1e29]),
        ("waist_from_beam", &[2e-20, 1e33, 1e-6, 1.1]),
    ];
    let text = include_str!("sverif/generated/fresh_points.tsv");
    for (name, input) in cases {
        // These direct textbook intermediates overflow only in f32.
        let large = if *name == "thin_lens_image" {
            input[0] * input[1]
        } else {
            input
                .iter()
                .map(|v| v.abs())
                .fold(0.0_f64, f64::max)
                .powi(2)
        };
        assert!(large.is_finite() && large > f64::from(f32::MAX));
        for kind in ["f32", "f64"] {
            let expected: Vec<_> = input
                .iter()
                .map(|v| {
                    if kind == "f32" {
                        f64::from(<f32 as Float>::from_f64(*v)).to_bits()
                    } else {
                        v.to_bits()
                    }
                })
                .collect();
            let count = text
                .lines()
                .filter(|l| !l.starts_with('#'))
                .skip(1)
                .map(|l| l.split('\t').collect::<Vec<_>>())
                .filter(|f| {
                    f[0] == kind
                        && f[1] == *name
                        && input_key(f[3]).into_iter().flatten().collect::<Vec<_>>() == expected
                })
                .inspect(|f| assert_eq!(f[4], "-", "finite oracle answer"))
                .count();
            assert!(count > 0, "{kind} {name}: missing overflow oracle");
        }
        let (failures, _) = fresh::<f32>("f32", Some(name));
        common::finish(name, &failures);
        let (failures, _) = fresh::<f64>("f64", Some(name));
        common::finish(name, &failures);
    }
}

property!(d2_17_unequal_indices_independent_trace, || {
    let t = T::from_f64;
    let (n1, n2, c, h, u, distance) = (1.125, 1.625, 0.25, 0.125, 0.0625, 0.375);
    let m = curved_interface(t(c), t(n1), t(n2)).unwrap();
    let slope = (n1 * u - (n2 - n1) * c * h) / n2;
    let refracted = trace_ray(m, Ray::new(t(h), t(u))).unwrap();
    near(refracted.height, t(h));
    near(refracted.slope, t(slope));
    near(determinant(m).unwrap(), t(n1 / n2));
    let propagated = trace_ray(propagation(t(distance)).unwrap(), refracted).unwrap();
    near(propagated.height, t(h + distance * slope));
    // Independently divide the complex numerator and denominator in f64.
    let (re, im) = (0.3125, 0.6875);
    let (cc, dd) = (-(n2 - n1) * c / n2, n1 / n2);
    let (dr, di) = (cc * re + dd, cc * im);
    let norm = dr * dr + di * di;
    let q = transform_q(m, Complex::new(t(re), t(im))).unwrap();
    near(q.re, t((re * dr + im * di) / norm));
    near(q.im, t((im * dr - re * di) / norm));
    let mirror = trace_ray(curved_mirror(t(c)).unwrap(), Ray::new(t(h), t(u))).unwrap();
    near(mirror.height, t(h));
    near(mirror.slope, t(u - 2.0 * c * h));
});

property!(d3_23_center_of_curvature_polynomial, || {
    // Dyadic h,c,u make A = n(hc+u) exactly zero in both precisions.
    let t = T::from_f64;
    let (h, c, hb, ub, n, n2) = (0.25, 0.5, 0.125, 0.0625, 1.25, 1.75);
    let out = surface_seidel(
        t(c),
        t(n),
        t(n2),
        Ray::new(t(h), t(-h * c)),
        Ray::new(t(hb), t(ub)),
    )
    .unwrap();
    let ab = n * (hb * c + ub);
    // At A=0: S_V = 2 h hbar c Abar^2 delta(1/n) - h Abar^3 delta(1/n^2).
    let expected = 2.0 * h * hb * c * ab * ab * (1.0 / n2 - 1.0 / n)
        - h * ab * ab * ab * (1.0 / (n2 * n2) - 1.0 / (n * n));
    same(out.spherical.abs(), T::ZERO);
    same(out.coma.abs(), T::ZERO);
    near(out.distortion, t(expected));
    assert!(out.distortion.abs() > T::ZERO);
});

property!(d3_24_integer_and_sequence_extremes, || {
    let t = T::from_f64;
    let m = RayMatrix::new(t(1.25), t(0.25), t(-0.5), t(0.7));
    matrix_near(matrix_power(m, 0).unwrap(), RayMatrix::identity());
    for ((_, got), (_, expected)) in abcd(matrix_power(m, 1).unwrap()).into_iter().zip(abcd(m)) {
        same(got, expected);
    }
    matrix_near(
        matrix_power(RayMatrix::<T>::identity(), u32::MAX).unwrap(),
        RayMatrix::identity(),
    );
    assert!(matches!(
        matrix_power(RayMatrix::new(t(2.0), T::ZERO, T::ZERO, t(2.0)), u32::MAX),
        Err(Error::NoValue { .. })
    ));
    invalid_named(
        matrix_power(RayMatrix::new(T::NAN, T::ZERO, T::ZERO, T::ONE), 0),
        "m",
        "zero power validates",
    );
    let phase = core::f64::consts::FRAC_PI_4;
    for order in [0, 1, u32::MAX] {
        near(
            gouy_phase_hermite_gauss(T::ONE, T::ONE, order, order).unwrap(),
            t((2.0 * f64::from(order) + 1.0) * phase),
        );
        for l in [i32::MIN, -1, 0, 1, i32::MAX] {
            near(
                gouy_phase_laguerre_gauss(T::ONE, T::ONE, order, l).unwrap(),
                t((2.0 * f64::from(order) + f64::from(l.unsigned_abs()) + 1.0) * phase),
            );
        }
    }
    matrix_near(system_matrix::<T>(&[]).unwrap(), RayMatrix::identity());
    matrix_near(system_matrix(&[m]).unwrap(), m);
    let p = RayMatrix::new(T::ONE, t(0.125), T::ZERO, T::ONE);
    matrix_near(
        system_matrix(&[p; 1024]).unwrap(),
        RayMatrix::new(T::ONE, t(128.0), T::ZERO, T::ONE),
    );
    let r = Ray::new(t(0.1), t(0.02));
    let zero = system_seidel(&[], &[T::ONE], &[], r, r).unwrap();
    for value in seidel_values(zero) {
        same(value, T::ZERO);
    }
    invalid_named(
        system_seidel(&[t(0.2)], &[T::ONE], &[], r, r),
        "indices",
        "short indices",
    );
    invalid_named(
        system_seidel(&[t(0.2)], &[T::ONE, t(1.5), T::ONE], &[], r, r),
        "indices",
        "long indices",
    );
    invalid_named(
        system_seidel(&[t(0.2), t(-0.2)], &[T::ONE, t(1.5), T::ONE], &[], r, r),
        "gaps",
        "short gaps",
    );
    invalid_named(
        system_seidel(&[t(0.2)], &[T::ONE, t(1.5)], &[T::ONE], r, r),
        "gaps",
        "long gaps",
    );
});

property!(d3_25_matching_and_real_ray_boundaries, || {
    let t = T::from_f64;
    let f0 = T::PI; // w1=w2=lambda=n=1, so the threshold is the typed pi.
    let below = f0 - T::EPSILON * f0;
    let above = f0 + T::EPSILON * f0;
    assert!(matches!(
        mode_matching_distances(T::ONE, T::ONE, below, T::ONE, T::ONE),
        Err(Error::NoValue { .. })
    ));
    let (d1, d2) = mode_matching_distances(T::ONE, T::ONE, f0, T::ONE, T::ONE).unwrap();
    same(d1, f0);
    same(d2, f0);
    let (d1, d2) = mode_matching_distances(T::ONE, T::ONE, above, T::ONE, T::ONE).unwrap();
    assert!(d1 > above && d2 > above);
    // Normal incidence just inside the tangent sphere succeeds at equal indices.
    assert!(
        real_refract(
            T::ONE,
            T::ONE,
            T::ONE,
            Ray::new(T::ONE - T::EPSILON, T::ZERO)
        )
        .is_ok()
    );
    for y in [T::ONE, T::ONE + T::EPSILON] {
        assert!(matches!(
            real_refract(T::ONE, T::ONE, T::ONE, Ray::new(y, T::ZERO)),
            Err(Error::NoValue { .. })
        ));
    }
    // For a flat n1=2 -> n2=1 interface tan(critical angle)=1/sqrt(3).
    let critical = t(1.0 / 3.0_f64.sqrt());
    let margin = t(32.0) * T::EPSILON;
    assert!(
        real_refract(
            T::ZERO,
            t(2.0),
            T::ONE,
            Ray::new(T::ZERO, critical * (T::ONE - margin))
        )
        .is_ok()
    );
    assert!(matches!(
        real_refract(
            T::ZERO,
            t(2.0),
            T::ONE,
            Ray::new(T::ZERO, critical * (T::ONE + margin))
        ),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        real_refract(T::ONE, T::ONE, t(1.5), Ray::new(t(2.0), T::ONE)),
        Err(Error::NoValue { .. })
    ));
});

#[test]
fn d3_26_underflow_and_f32_rounded_boundaries() {
    // A positive exact overlap may round to zero, which is allowed.
    same(
        mode_overlap(Complex::new(-1e30_f32, 1e-20), Complex::new(1e30, 1e-20)).unwrap(),
        0.0,
    );
    same(
        mode_overlap(
            Complex::new(-1e200_f64, 1e-200),
            Complex::new(1e200, 1e-200),
        )
        .unwrap(),
        0.0,
    );
    let separation = 1.0 + f64::from(f32::EPSILON) / 4.0;
    assert!(thin_lens_image(1.0_f64, separation).is_ok());
    assert!(matches!(
        thin_lens_image(1.0_f32, <f32 as Float>::from_f64(separation)),
        Err(Error::NoValue { .. })
    ));
    assert!(curved_mirror(f64::from(f32::MAX)).is_ok());
    assert!(matches!(
        curved_mirror(f32::MAX),
        Err(Error::NoValue { .. })
    ));
}

fn finite_field_domain(function: &str, name: &str, i: usize, x: f64) -> bool {
    match name {
        "m2" => x >= 1.0,
        "thickness" | "gradient" => x >= 0.0,
        "lens_index" if matches!(function, "thin_lens_seidel" | "best_form_shape") => x > 1.0,
        "waist" => i != 4 || x > 0.0,
        "q" => i != 5 || x > 0.0,
        "q1" => i != 1 || x > 0.0,
        "q2" => i != 3 || x > 0.0,
        "focal_length" if function == "mode_matching_distances" => x > 0.0,
        "focal_length" | "abbe" | "abbe_1" | "abbe_2" => x.abs() > 0.0,
        "power" if matches!(function, "thin_lens_seidel" | "achromat_powers") => x.abs() > 0.0,
        "length" if function != "grin_medium" => x > 0.0,
        "waist_radius" | "beam_radius" | "rayleigh_range" | "wavelength" | "waist_in"
        | "waist_out" | "indices" => x > 0.0,
        field if field.starts_with("index") || field.ends_with("_index") => x > 0.0,
        _ => true,
    }
}

fn finite_fields<T: Float>(subnormal: T) {
    for case in FIELD_PROBES {
        for (i, name) in case.3.split_whitespace().enumerate() {
            for x in [T::ZERO, -T::ZERO, T::from_f64(-0.5), subnormal, T::MAX] {
                let got = probe(case, &[(i, x)]);
                if finite_field_domain(case.0, name, i, x.to_f64()) {
                    assert!(
                        !matches!(got, Err(Error::InvalidInput { .. })),
                        "{} {name} field {i} {x:?}: {got:?}",
                        case.0
                    );
                    if let Ok(y) = got {
                        assert!(y.is_finite(), "{} {name}", case.0);
                    }
                } else {
                    invalid_named(got, name, case.0);
                }
            }
        }
    }
}

#[test]
fn d3_17_finite_extremes_every_field_both_types() {
    finite_fields(f64::from_bits(1));
    finite_fields(f32::from_bits(1));
}
