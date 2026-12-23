//! Shared, read-only snapshot collector for the pin test and explicit generator.

use core::fmt::Write;
use ricemath_paraxial::{Complex, Float, Ray, RayMatrix, SeidelSums, Waist};
use ricemath_paraxial::{beam, cardinal, cavity, gaussian, lens, matrix, seidel};
use std::path::Path;

pub(crate) trait NativeBits: Float {
    fn bits(self) -> u64;
}
impl NativeBits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl NativeBits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

/// Source signatures, with whitespace normalized and associated functions qualified.
pub(crate) fn signatures() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = String::new();
    let entries = std::fs::read_dir(root.join("src")).unwrap_or_else(|e| panic!("src: {e}"));
    let mut paths = entries
        .map(|entry| entry.unwrap_or_else(|e| panic!("src entry: {e}")).path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect::<Vec<_>>();
    paths.sort();
    for path in paths {
        let module = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default();
        let source =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut owner = if module == "float" { "Float" } else { module }.to_owned();
        let mut lines = source.lines().peekable();
        while let Some(line) = lines.next() {
            let trimmed = line.trim();
            if module == "float" && trimmed.starts_with("macro_rules!") {
                break;
            }
            if module == "types" && trimmed.starts_with("impl<T") {
                trimmed
                    .split('>')
                    .nth(1)
                    .unwrap_or_default()
                    .trim()
                    .split('<')
                    .next()
                    .unwrap_or_default()
                    .clone_into(&mut owner);
            }
            let public = trimmed.starts_with("pub fn ") || trimmed.starts_with("pub const fn ");
            let float_method =
                module == "float" && trimmed.starts_with("fn ") && !trimmed.contains('{');
            if !public && !float_method {
                continue;
            }
            let mut signature = trimmed.to_owned();
            while !signature.contains('{') && !signature.contains(';') {
                let Some(next) = lines.next() else {
                    break;
                };
                signature.push(' ');
                signature.push_str(next.trim());
            }
            let signature = signature.split(['{', ';']).next().unwrap_or_default();
            let name = signature
                .split("fn ")
                .nth(1)
                .unwrap_or_default()
                .split(['<', '('])
                .next()
                .unwrap_or_default();
            let normalized = signature.split_whitespace().collect::<Vec<_>>().join(" ");
            let _ = writeln!(out, "rust {owner}::{name} {normalized}");
        }
    }
    out.push_str(&exports(root));
    out.push_str(&c_signatures(root));
    out
}

fn c_signatures(root: &Path) -> String {
    let mut out = String::new();
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_paraxial.h")).unwrap_or_default();
    let mut declaration = String::new();
    for line in header.lines() {
        if declaration.is_empty() && !line.contains("rm_paraxial_") {
            continue;
        }
        if line.trim_start().starts_with(['*', '/', '#']) {
            continue;
        }
        declaration.push(' ');
        declaration.push_str(line.trim());
        if line.contains(';') {
            if declaration.contains('(') {
                let normalized = declaration.split_whitespace().collect::<Vec<_>>().join(" ");
                let _ = writeln!(out, "c {normalized}");
            }
            declaration.clear();
        }
    }
    out
}

fn exports(root: &Path) -> String {
    let source = std::fs::read_to_string(root.join("src/lib.rs")).unwrap_or_default();
    let mut out = String::new();
    let mut lines = source.lines();
    while let Some(line) = lines.next() {
        let Some(start) = line.strip_prefix("pub use ") else {
            continue;
        };
        let mut declaration = start.to_owned();
        while !declaration.contains(';') {
            let Some(next) = lines.next() else {
                break;
            };
            declaration.push_str(next.trim());
        }
        if let Some((module, names)) = declaration.split_once("::{") {
            for name in names
                .trim_end_matches("};")
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let _ = writeln!(out, "export {module}::{name}");
            }
        } else {
            let _ = writeln!(out, "export {}", declaration.trim_end_matches(';'));
        }
    }
    out
}

macro_rules! save {
    ($out:ident, $kind:ident, $point:ident, $T:ty; $name:ident, $call:expr, $fields:expr) => {{
        let value = $call
            .unwrap_or_else(|e| panic!("{} {} point={}: {e}", stringify!($name), $kind, $point));
        let fields: Vec<$T> = ($fields)(value);
        let bits = fields
            .iter()
            .map(|v| format!("{:016x}", v.bits()))
            .collect::<Vec<_>>()
            .join(" ");
        let _ = writeln!(
            $out,
            "bits {} {} point={} {bits}",
            $kind,
            stringify!($name),
            $point
        );
    }};
}
macro_rules! scalar {
            ($out:ident, $kind:ident, $point:ident, $T:ty; $name:ident, $call:expr) => {
                save!($out, $kind, $point, $T; $name, $call, |v| vec![v]);
            };
        }
macro_rules! mat {
            ($out:ident, $kind:ident, $point:ident, $T:ty; $name:ident, $call:expr) => {
                save!($out, $kind, $point, $T; $name, $call, |v: RayMatrix<$T>| vec![v.a, v.b, v.c, v.d]);
            };
        }
macro_rules! waist {
            ($out:ident, $kind:ident, $point:ident, $T:ty; $name:ident, $call:expr) => {
                save!($out, $kind, $point, $T; $name, $call, |v: Waist<$T>| vec![v.radius, v.position]);
            };
        }
macro_rules! pair {
            ($out:ident, $kind:ident, $point:ident, $T:ty; $name:ident, $call:expr) => {
                save!($out, $kind, $point, $T; $name, $call, |(a, b)| vec![a, b]);
            };
        }
macro_rules! complex {
            ($out:ident, $kind:ident, $point:ident, $T:ty; $name:ident, $call:expr) => {
                save!($out, $kind, $point, $T; $name, $call, |v: Complex<$T>| vec![v.re, v.im]);
            };
        }
macro_rules! image {
            ($out:ident, $kind:ident, $point:ident, $T:ty; $name:ident, $call:expr) => {
                save!($out, $kind, $point, $T; $name, $call, |v: ricemath_paraxial::Image<$T>| vec![
                    v.distance,
                    v.magnification
                ]);
            };
        }
macro_rules! ray {
            ($out:ident, $kind:ident, $point:ident, $T:ty; $name:ident, $call:expr) => {
                save!($out, $kind, $point, $T; $name, $call, |v: Ray<$T>| vec![v.height, v.slope]);
            };
        }
macro_rules! seidel {
            ($out:ident, $kind:ident, $point:ident, $T:ty; $name:ident, $call:expr) => {
                save!($out, $kind, $point, $T; $name, $call, |v: SeidelSums<$T>| vec![
                    v.spherical,
                    v.coma,
                    v.astigmatism,
                    v.petzval,
                    v.distortion
                ]);
            };
        }

fn matrix_results<T: NativeBits>(out: &mut String, kind: &str, point: u32) {
    let x = T::from_f64(1.0 + f64::from(point) / 4.0);
    let one = T::ONE;
    let small = T::from_f64(0.001) * x;
    let m = RayMatrix::new(T::HALF, x, -T::from_f64(0.75) / x, T::HALF);
    let r = Ray::new(small, T::from_f64(0.02));
    mat!(out, kind, point, T; propagation, matrix::propagation(x));
    mat!(out, kind, point, T; thin_lens, matrix::thin_lens(x));
    mat!(out, kind, point, T; curved_mirror, matrix::curved_mirror(x));
    mat!(out, kind, point, T;
        curved_interface,
        matrix::curved_interface(x, one, T::from_f64(1.5))
    );
    mat!(out, kind, point, T; compose, matrix::compose(m, m));
    mat!(out, kind, point, T; grin_medium, matrix::grin_medium(x, T::HALF));
    mat!(out, kind, point, T; matrix_power, matrix::matrix_power(m, point));
    mat!(out, kind, point, T; system_matrix, matrix::system_matrix(&[m, m, m]));
    ray!(out, kind, point, T; trace_ray, matrix::trace_ray(m, r));
    ray!(out, kind, point, T;
        real_refract,
        matrix::real_refract(x, one, T::from_f64(1.5), r)
    );
    ray!(out, kind, point, T; real_transfer, matrix::real_transfer(x, r));
    scalar!(out, kind, point, T; determinant, matrix::determinant(m));
}

fn gaussian_results<T: NativeBits>(out: &mut String, kind: &str, point: u32) {
    let x = T::from_f64(1.0 + f64::from(point) / 4.0);
    let one = T::ONE;
    let small = T::from_f64(0.001) * x;
    let wavelength = T::from_f64(1e-6);
    scalar!(out, kind, point, T;
        rayleigh_range,
        gaussian::rayleigh_range(small, wavelength, one)
    );
    scalar!(out, kind, point, T; beam_radius, gaussian::beam_radius(small, one, x));
    scalar!(out, kind, point, T; wavefront_curvature, gaussian::wavefront_curvature(one, x));
    scalar!(out, kind, point, T; gouy_phase, gaussian::gouy_phase(one, x));
    scalar!(out, kind, point, T;
        divergence_half_angle,
        gaussian::divergence_half_angle(small, wavelength, one)
    );
    waist!(out, kind, point, T;
        waist_from_beam,
        gaussian::waist_from_beam(small, x, wavelength, one)
    );
    scalar!(out, kind, point, T;
        rayleigh_range_m2,
        gaussian::rayleigh_range_m2(small, wavelength, one, x)
    );
    scalar!(out, kind, point, T;
        divergence_half_angle_m2,
        gaussian::divergence_half_angle_m2(small, wavelength, one, x)
    );
    scalar!(out, kind, point, T;
        gouy_phase_hermite_gauss,
        gaussian::gouy_phase_hermite_gauss(one, x, point, 2)
    );
    scalar!(out, kind, point, T;
        gouy_phase_laguerre_gauss,
        gaussian::gouy_phase_laguerre_gauss(one, x, point, -2)
    );
}

fn beam_results<T: NativeBits>(out: &mut String, kind: &str, point: u32) {
    let x = T::from_f64(1.0 + f64::from(point) / 4.0);
    let one = T::ONE;
    let small = T::from_f64(0.001) * x;
    let wavelength = T::from_f64(1e-6);
    let m = RayMatrix::new(T::HALF, x, -T::from_f64(0.75) / x, T::HALF);
    let q = Complex::new(x, one);
    complex!(out, kind, point, T; transform_q, beam::transform_q(m, q));
    waist!(out, kind, point, T;
        waist_after_system,
        beam::waist_after_system(m, Waist::new(small, x), wavelength, one, one)
    );
    scalar!(out, kind, point, T; mode_overlap, beam::mode_overlap(q, Complex::new(one, x)));
    pair!(out, kind, point, T;
        mode_matching_distances,
        beam::mode_matching_distances(small, small, T::from_f64(20.0), wavelength, one)
    );
}

fn cavity_results<T: NativeBits>(out: &mut String, kind: &str, point: u32) {
    let x = T::from_f64(1.0 + f64::from(point) / 4.0);
    let wavelength = T::from_f64(1e-6);
    let m = RayMatrix::new(T::HALF, x, -T::from_f64(0.75) / x, T::HALF);
    scalar!(out, kind, point, T; g_parameter, cavity::g_parameter(x, T::from_f64(0.2)));
    waist!(out, kind, point, T;
        cavity_waist,
        cavity::cavity_waist(x, T::from_f64(0.2), T::from_f64(0.3), wavelength)
    );
    pair!(out, kind, point, T;
        mirror_spot_radii,
        cavity::mirror_spot_radii(x, T::from_f64(0.2), T::from_f64(0.3), wavelength)
    );
    scalar!(out, kind, point, T;
        gouy_phase_one_pass,
        cavity::gouy_phase_one_pass(x, T::from_f64(0.2), T::from_f64(0.3))
    );
    scalar!(out, kind, point, T; round_trip_stability, cavity::round_trip_stability(m));
    complex!(out, kind, point, T; round_trip_q, cavity::round_trip_q(m));
    scalar!(out, kind, point, T; round_trip_gouy, cavity::round_trip_gouy(m));
}

fn lens_results<T: NativeBits>(out: &mut String, kind: &str, point: u32) {
    let x = T::from_f64(1.0 + f64::from(point) / 4.0);
    let one = T::ONE;
    mat!(out, kind, point, T;
        thick_lens_matrix,
        lens::thick_lens_matrix(x, -x, T::from_f64(0.01), T::from_f64(1.5), one)
    );
    scalar!(out, kind, point, T;
        thick_lens_focal_length,
        lens::thick_lens_focal_length(x, -x, T::from_f64(0.01), T::from_f64(1.5), one)
    );
    image!(out, kind, point, T; thin_lens_image, lens::thin_lens_image(one, x));
    scalar!(out, kind, point, T;
        abbe_number,
        lens::abbe_number(T::from_f64(1.5), T::from_f64(1.6), x)
    );
    scalar!(out, kind, point, T;
        partial_dispersion,
        lens::partial_dispersion(T::from_f64(1.7), x, T::from_f64(1.6), one)
    );
    scalar!(out, kind, point, T; axial_colour, lens::axial_colour(x, T::from_f64(50.0)));
    pair!(out, kind, point, T;
        achromat_powers,
        lens::achromat_powers(x, T::from_f64(50.0), T::from_f64(30.0))
    );
    scalar!(out, kind, point, T;
        secondary_spectrum,
        lens::secondary_spectrum(
            x,
            T::HALF,
            T::from_f64(50.0),
            T::from_f64(0.4),
            T::from_f64(30.0)
        )
    );
}

fn cardinal_results<T: NativeBits>(out: &mut String, kind: &str, point: u32) {
    let x = T::from_f64(1.0 + f64::from(point) / 4.0);
    let one = T::ONE;
    let m = RayMatrix::new(T::HALF, x, -T::from_f64(0.75) / x, T::HALF);
    save!(out, kind, point, T;
        cardinal_points,
        cardinal::cardinal_points(m, one, x),
        |v: ricemath_paraxial::CardinalPoints<T>| vec![
            v.power,
            v.front_focal_point,
            v.back_focal_point,
            v.front_principal_point,
            v.back_principal_point,
            v.front_nodal_point,
            v.back_nodal_point
        ]
    );
    image!(out, kind, point, T; system_image, cardinal::system_image(m, x));
    mat!(out, kind, point, T;
        matrix_from_cardinal,
        cardinal::matrix_from_cardinal(x, T::from_f64(0.1), T::from_f64(0.2), one, one)
    );
}

fn seidel_results<T: NativeBits>(out: &mut String, kind: &str, point: u32) {
    let x = T::from_f64(1.0 + f64::from(point) / 4.0);
    let one = T::ONE;
    let small = T::from_f64(0.001) * x;
    let r = Ray::new(small, T::from_f64(0.02));
    let sums = SeidelSums {
        spherical: small,
        coma: small,
        astigmatism: small,
        petzval: small,
        distortion: small,
    };
    seidel!(out, kind, point, T;
        surface_seidel,
        seidel::surface_seidel(x, one, T::from_f64(1.5), r, r)
    );
    seidel!(out, kind, point, T; stop_shift_seidel, seidel::stop_shift_seidel(sums, x));
    seidel!(out, kind, point, T;
        thin_lens_seidel,
        seidel::thin_lens_seidel(x, T::from_f64(1.5), T::HALF, T::HALF, small, small)
    );
    scalar!(out, kind, point, T; best_form_shape, seidel::best_form_shape(x, T::HALF));
}

fn results<T: NativeBits>(kind: &str) -> String {
    let mut out = String::new();
    for point in 1..=3 {
        matrix_results::<T>(&mut out, kind, point);
        gaussian_results::<T>(&mut out, kind, point);
        beam_results::<T>(&mut out, kind, point);
        cavity_results::<T>(&mut out, kind, point);
        lens_results::<T>(&mut out, kind, point);
        cardinal_results::<T>(&mut out, kind, point);
        seidel_results::<T>(&mut out, kind, point);
    }
    out
}

pub(crate) fn snapshot() -> String {
    format!(
        "{}{}{}",
        signatures(),
        results::<f64>("f64"),
        results::<f32>("f32")
    )
}
