//! Replays each example line of `docs/excel-xll.md` through the Rust functions and compares the printed result.
//!
//! An example line is `=PARAXIAL.NAME(arguments) -> result` inside a fenced `text` block.
//! An argument is a number or a range in braces. The ignored test `print_page_examples` prints each replayed line.

use ricemath_paraxial::{Complex, Ray, RayMatrix, SeidelSums, Waist};
use ricemath_paraxial::{beam, cardinal, cavity, gaussian, lens, matrix, seidel};

const PAGE: &str = include_str!("../docs/excel-xll.md");

enum Arg {
    Num(f64),
    Range(Vec<f64>),
}

fn parse_args(text: &str) -> Vec<Arg> {
    let mut args = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        if let Some(inner) = rest.strip_prefix('{') {
            let end = inner.find('}').expect("closing brace");
            let items = inner[..end]
                .split(',')
                .map(|t| t.trim().parse().expect("number"))
                .collect();
            args.push(Arg::Range(items));
            rest = inner[end + 1..].trim_start_matches([',', ' ']);
        } else {
            let end = rest.find(',').unwrap_or(rest.len());
            args.push(Arg::Num(rest[..end].trim().parse().expect("number")));
            rest = rest[end..].trim_start_matches([',', ' ']);
        }
    }
    args
}

fn mat(a: &Arg) -> RayMatrix<f64> {
    match a {
        Arg::Range(v) if v.len() == 4 => RayMatrix::new(v[0], v[1], v[2], v[3]),
        _ => panic!("expected a range of four numbers"),
    }
}

fn ray(a: &Arg) -> Ray<f64> {
    match a {
        Arg::Range(v) if v.len() == 2 => Ray::new(v[0], v[1]),
        _ => panic!("expected a range of two numbers"),
    }
}

fn num(a: &Arg) -> f64 {
    match a {
        Arg::Num(x) => *x,
        Arg::Range(_) => panic!("expected a number"),
    }
}

fn flat(m: RayMatrix<f64>) -> Vec<f64> {
    vec![m.a, m.b, m.c, m.d]
}

fn sums(s: SeidelSums<f64>) -> Vec<f64> {
    vec![s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]
}

fn pair(r: Ray<f64>) -> Vec<f64> {
    vec![r.height, r.slope]
}

fn waist(w: Waist<f64>) -> Vec<f64> {
    vec![w.radius, w.position]
}

fn one(x: f64) -> Vec<f64> {
    vec![x]
}

fn range_of(a: &Arg) -> &Vec<f64> {
    match a {
        Arg::Range(v) => v,
        Arg::Num(_) => panic!("expected a range"),
    }
}

/// Give the cells of the result, or `None` for a `#NUM!` error.
fn replay(name: &str, a: &[Arg]) -> Option<Vec<f64>> {
    let n = |i: usize| num(&a[i]);
    match name {
        "TRANSFORM_Q" => {
            let q = range_of(&a[1]);
            beam::transform_q(mat(&a[0]), Complex::new(q[0], q[1]))
                .ok()
                .map(|c| vec![c.re, c.im])
        }
        "WAIST_AFTER_SYSTEM" => {
            let w = range_of(&a[1]);
            beam::waist_after_system(mat(&a[0]), Waist::new(w[0], w[1]), n(2), n(3), n(4))
                .ok()
                .map(waist)
        }
        "CARDINAL_POINTS" => cardinal::cardinal_points(mat(&a[0]), n(1), n(2))
            .ok()
            .map(|c| {
                vec![
                    c.power,
                    c.front_focal_point,
                    c.back_focal_point,
                    c.front_principal_point,
                    c.back_principal_point,
                    c.front_nodal_point,
                    c.back_nodal_point,
                ]
            }),
        "G_PARAMETER" => cavity::g_parameter(n(0), n(1)).ok().map(one),
        "PROPAGATION" => matrix::propagation(n(0)).ok().map(flat),
        "THIN_LENS" => matrix::thin_lens(n(0)).ok().map(flat),
        "CURVED_MIRROR" => matrix::curved_mirror(n(0)).ok().map(flat),
        "CURVED_INTERFACE" => matrix::curved_interface(n(0), n(1), n(2)).ok().map(flat),
        "COMPOSE" => matrix::compose(mat(&a[0]), mat(&a[1])).ok().map(flat),
        "TRACE_RAY" => matrix::trace_ray(mat(&a[0]), ray(&a[1])).ok().map(pair),
        "DETERMINANT" => matrix::determinant(mat(&a[0])).ok().map(one),
        "RAYLEIGH_RANGE" => gaussian::rayleigh_range(n(0), n(1), n(2)).ok().map(one),
        "BEAM_RADIUS" => gaussian::beam_radius(n(0), n(1), n(2)).ok().map(one),
        "WAVEFRONT_CURVATURE" => gaussian::wavefront_curvature(n(0), n(1)).ok().map(one),
        "GOUY_PHASE" => gaussian::gouy_phase(n(0), n(1)).ok().map(one),
        "DIVERGENCE_HALF_ANGLE" => gaussian::divergence_half_angle(n(0), n(1), n(2))
            .ok()
            .map(one),
        "WAIST_FROM_BEAM" => gaussian::waist_from_beam(n(0), n(1), n(2), n(3))
            .ok()
            .map(waist),
        "CAVITY_WAIST" => cavity::cavity_waist(n(0), n(1), n(2), n(3)).ok().map(waist),
        "GOUY_PHASE_ONE_PASS" => cavity::gouy_phase_one_pass(n(0), n(1), n(2)).ok().map(one),
        other => replay_lens(other, a),
    }
}

/// Give the cells of the lens, system and Seidel examples.
fn replay_lens(name: &str, a: &[Arg]) -> Option<Vec<f64>> {
    let n = |i: usize| num(&a[i]);
    match name {
        "THICK_LENS_MATRIX" => lens::thick_lens_matrix(n(0), n(1), n(2), n(3), n(4))
            .ok()
            .map(flat),
        "THICK_LENS_FOCAL_LENGTH" => lens::thick_lens_focal_length(n(0), n(1), n(2), n(3), n(4))
            .ok()
            .map(one),
        "THIN_LENS_IMAGE" => lens::thin_lens_image(n(0), n(1))
            .ok()
            .map(|i| vec![i.distance, i.magnification]),
        "SURFACE_SEIDEL" => seidel::surface_seidel(n(0), n(1), n(2), ray(&a[3]), ray(&a[4]))
            .ok()
            .map(sums),
        "MIRROR_SPOT_RADII" => cavity::mirror_spot_radii(n(0), n(1), n(2), n(3))
            .ok()
            .map(|(x, y)| vec![x, y]),
        "SYSTEM_MATRIX" => {
            let list: Vec<RayMatrix<f64>> = range_of(&a[0])
                .chunks(4)
                .map(|c| RayMatrix::new(c[0], c[1], c[2], c[3]))
                .collect();
            matrix::system_matrix(&list).ok().map(flat)
        }
        "ABBE_NUMBER" => lens::abbe_number(n(0), n(1), n(2)).ok().map(one),
        "PARTIAL_DISPERSION" => lens::partial_dispersion(n(0), n(1), n(2), n(3))
            .ok()
            .map(one),
        "AXIAL_COLOUR" => lens::axial_colour(n(0), n(1)).ok().map(one),
        "SECONDARY_SPECTRUM" => lens::secondary_spectrum(n(0), n(1), n(2), n(3), n(4))
            .ok()
            .map(one),
        "GRIN_MEDIUM" => matrix::grin_medium(n(0), n(1)).ok().map(flat),
        "REAL_REFRACT" => matrix::real_refract(n(0), n(1), n(2), ray(&a[3]))
            .ok()
            .map(pair),
        "REAL_TRANSFER" => matrix::real_transfer(n(0), ray(&a[1])).ok().map(pair),
        "STOP_SHIFT_SEIDEL" => {
            let s = range_of(&a[0]);
            let input = SeidelSums {
                spherical: s[0],
                coma: s[1],
                astigmatism: s[2],
                petzval: s[3],
                distortion: s[4],
            };
            seidel::stop_shift_seidel(input, n(1)).ok().map(sums)
        }
        "THIN_LENS_SEIDEL" => seidel::thin_lens_seidel(n(0), n(1), n(2), n(3), n(4), n(5))
            .ok()
            .map(sums),
        "BEST_FORM_SHAPE" => seidel::best_form_shape(n(0), n(1)).ok().map(one),
        other => panic!("no replay for {other}"),
    }
}

/// Print one number with 12 significant digits, as the C format `%.12g` does.
fn show(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    let sci = format!("{x:.11e}");
    let (mantissa, exp) = sci.split_once('e').expect("exponent");
    let exp: i32 = exp.parse().expect("exponent number");
    if !(-4..12).contains(&exp) {
        let m = mantissa.trim_end_matches('0').trim_end_matches('.');
        return format!("{m}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs());
    }
    let places = usize::try_from(11 - exp).expect("places");
    let fixed = format!("{x:.places$}");
    if fixed.contains('.') {
        fixed
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        fixed
    }
}

fn render(cells: Option<Vec<f64>>) -> String {
    match cells {
        None => "#NUM!".to_string(),
        Some(v) if v.len() == 1 => show(v[0]),
        Some(v) => format!(
            "{{{}}}",
            v.iter().map(|x| show(*x)).collect::<Vec<_>>().join(", ")
        ),
    }
}

fn close(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (Ok(x), Ok(y)) = (a.parse::<f64>(), b.parse::<f64>()) else {
        return false;
    };
    (x - y).abs() <= 1e-11 * x.abs().max(y.abs())
}

fn same(shown: &str, got: &str) -> bool {
    let split = |s: &str| {
        s.trim_matches(['{', '}'])
            .split(", ")
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let (p, q) = (split(shown), split(got));
    p.len() == q.len() && p.iter().zip(&q).all(|(x, y)| close(x, y))
}

fn example_lines() -> Vec<&'static str> {
    let mut found = Vec::new();
    let mut inside = false;
    for raw in PAGE.lines() {
        let line = raw.trim_start();
        if line.starts_with("```") {
            inside = !inside && line == "```text";
        } else if inside && line.starts_with("=PARAXIAL.") {
            found.push(line);
        }
    }
    found
}

fn replayed(line: &str) -> (String, String) {
    let (formula, shown) = line.split_once(" -> ").unwrap_or((line, ""));
    let open = formula.find('(').expect("open bracket");
    let name = &formula["=PARAXIAL.".len()..open];
    let args = parse_args(&formula[open + 1..formula.len() - 1]);
    (render(replay(name, &args)), shown.to_string())
}

#[test]
fn page_examples_match_the_library() {
    let lines = example_lines();
    assert!(
        lines.len() >= 35,
        "expected an example for each function, found {}",
        lines.len()
    );
    for line in lines {
        let (got, shown) = replayed(line);
        assert!(same(&shown, &got), "page: {line}\nlibrary: {got}");
    }
}

/// Print each replayed line: `cargo test --test excel_page_examples print_page_examples -- --ignored --nocapture`.
#[test]
#[ignore = "prints the replayed lines for the page"]
fn print_page_examples() {
    for line in example_lines() {
        let (got, _) = replayed(line);
        println!("{} -> {got}", line.split(" -> ").next().unwrap_or(line));
    }
}

#[test]
fn every_function_section_has_an_example() {
    let lines = example_lines();
    let mut count = 0;
    for id in PAGE.lines().filter_map(|l| l.strip_prefix("### `")) {
        let id = id.trim_end_matches('`').to_uppercase();
        let start = format!("=PARAXIAL.{id}(");
        assert!(
            lines.iter().any(|l| l.starts_with(&start)),
            "no example for {id}"
        );
        count += 1;
    }
    assert!(count >= 35, "found {count} function sections");
}
