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
    for module in [
        "matrix", "gaussian", "beam", "cavity", "lens", "cardinal", "seidel", "batch", "types",
        "float",
    ] {
        let source =
            std::fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap_or_default();
        let mut owner = if module == "float" { "Float" } else { module }.to_owned();
        let mut lines = source.lines().peekable();
        while let Some(line) = lines.next() {
            let trimmed = line.trim();
            if module == "float" && trimmed.starts_with("macro_rules!") {
                break;
            }
            if module == "types" && trimmed.starts_with("impl<T:") {
                owner = trimmed
                    .split_whitespace()
                    .nth(2)
                    .unwrap_or_default()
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

fn results<T: NativeBits>(kind: &str) -> String {
    let mut out = String::new();
    for point in 1..=3 {
        let x = T::from_f64(1.0 + f64::from(point) / 4.0);
        let one = T::ONE;
        let small = T::from_f64(0.001) * x;
        let wavelength = T::from_f64(1e-6);
        let m = RayMatrix::new(T::HALF, x, -T::from_f64(0.75) / x, T::HALF);
        let r = Ray::new(small, T::from_f64(0.02));
        let q = Complex::new(x, one);
        let sums = SeidelSums {
            spherical: small,
            coma: small,
            astigmatism: small,
            petzval: small,
            distortion: small,
        };
        macro_rules! save {
            ($name:ident, $call:expr, $fields:expr) => {{
                let value = $call
                    .unwrap_or_else(|e| panic!("{} {kind} point={point}: {e}", stringify!($name)));
                let fields: Vec<T> = ($fields)(value);
                let bits = fields
                    .iter()
                    .map(|v| format!("{:016x}", v.bits()))
                    .collect::<Vec<_>>()
                    .join(" ");
                let _ = writeln!(
                    out,
                    "bits {kind} {} point={point} {bits}",
                    stringify!($name)
                );
            }};
        }
        macro_rules! scalar {
            ($name:ident, $call:expr) => {
                save!($name, $call, |v| vec![v]);
            };
        }
        macro_rules! mat {
            ($name:ident, $call:expr) => {
                save!($name, $call, |v: RayMatrix<T>| vec![v.a, v.b, v.c, v.d]);
            };
        }
        macro_rules! waist {
            ($name:ident, $call:expr) => {
                save!($name, $call, |v: Waist<T>| vec![v.radius, v.position]);
            };
        }
        macro_rules! pair {
            ($name:ident, $call:expr) => {
                save!($name, $call, |(a, b)| vec![a, b]);
            };
        }
        macro_rules! complex {
            ($name:ident, $call:expr) => {
                save!($name, $call, |v: Complex<T>| vec![v.re, v.im]);
            };
        }
        macro_rules! image {
            ($name:ident, $call:expr) => {
                save!($name, $call, |v: ricemath_paraxial::Image<T>| vec![
                    v.distance,
                    v.magnification
                ]);
            };
        }
        macro_rules! ray {
            ($name:ident, $call:expr) => {
                save!($name, $call, |v: Ray<T>| vec![v.height, v.slope]);
            };
        }
        macro_rules! seidel {
            ($name:ident, $call:expr) => {
                save!($name, $call, |v: SeidelSums<T>| vec![
                    v.spherical,
                    v.coma,
                    v.astigmatism,
                    v.petzval,
                    v.distortion
                ]);
            };
        }
        mat!(propagation, matrix::propagation(x));
        mat!(thin_lens, matrix::thin_lens(x));
        mat!(curved_mirror, matrix::curved_mirror(x));
        mat!(
            curved_interface,
            matrix::curved_interface(x, one, T::from_f64(1.5))
        );
        mat!(compose, matrix::compose(m, m));
        mat!(grin_medium, matrix::grin_medium(x, T::HALF));
        mat!(matrix_power, matrix::matrix_power(m, point));
        mat!(system_matrix, matrix::system_matrix(&[m, m, m]));
        ray!(trace_ray, matrix::trace_ray(m, r));
        ray!(
            real_refract,
            matrix::real_refract(x, one, T::from_f64(1.5), r)
        );
        ray!(real_transfer, matrix::real_transfer(x, r));
        scalar!(determinant, matrix::determinant(m));
        scalar!(
            rayleigh_range,
            gaussian::rayleigh_range(small, wavelength, one)
        );
        scalar!(beam_radius, gaussian::beam_radius(small, one, x));
        scalar!(wavefront_curvature, gaussian::wavefront_curvature(one, x));
        scalar!(gouy_phase, gaussian::gouy_phase(one, x));
        scalar!(
            divergence_half_angle,
            gaussian::divergence_half_angle(small, wavelength, one)
        );
        waist!(
            waist_from_beam,
            gaussian::waist_from_beam(small, x, wavelength, one)
        );
        scalar!(
            rayleigh_range_m2,
            gaussian::rayleigh_range_m2(small, wavelength, one, x)
        );
        scalar!(
            divergence_half_angle_m2,
            gaussian::divergence_half_angle_m2(small, wavelength, one, x)
        );
        scalar!(
            gouy_phase_hermite_gauss,
            gaussian::gouy_phase_hermite_gauss(one, x, point, 2)
        );
        scalar!(
            gouy_phase_laguerre_gauss,
            gaussian::gouy_phase_laguerre_gauss(one, x, point, -2)
        );
        complex!(transform_q, beam::transform_q(m, q));
        waist!(
            waist_after_system,
            beam::waist_after_system(m, Waist::new(small, x), wavelength, one, one)
        );
        scalar!(mode_overlap, beam::mode_overlap(q, Complex::new(one, x)));
        pair!(
            mode_matching_distances,
            beam::mode_matching_distances(small, small, T::from_f64(20.0), wavelength, one)
        );
        scalar!(g_parameter, cavity::g_parameter(x, T::from_f64(0.2)));
        waist!(
            cavity_waist,
            cavity::cavity_waist(x, T::from_f64(0.2), T::from_f64(0.3), wavelength)
        );
        pair!(
            mirror_spot_radii,
            cavity::mirror_spot_radii(x, T::from_f64(0.2), T::from_f64(0.3), wavelength)
        );
        scalar!(
            gouy_phase_one_pass,
            cavity::gouy_phase_one_pass(x, T::from_f64(0.2), T::from_f64(0.3))
        );
        scalar!(round_trip_stability, cavity::round_trip_stability(m));
        complex!(round_trip_q, cavity::round_trip_q(m));
        scalar!(round_trip_gouy, cavity::round_trip_gouy(m));
        mat!(
            thick_lens_matrix,
            lens::thick_lens_matrix(x, -x, T::from_f64(0.01), T::from_f64(1.5), one)
        );
        scalar!(
            thick_lens_focal_length,
            lens::thick_lens_focal_length(x, -x, T::from_f64(0.01), T::from_f64(1.5), one)
        );
        image!(thin_lens_image, lens::thin_lens_image(one, x));
        scalar!(
            abbe_number,
            lens::abbe_number(T::from_f64(1.5), T::from_f64(1.6), x)
        );
        scalar!(
            partial_dispersion,
            lens::partial_dispersion(T::from_f64(1.7), x, T::from_f64(1.6), one)
        );
        scalar!(axial_colour, lens::axial_colour(x, T::from_f64(50.0)));
        pair!(
            achromat_powers,
            lens::achromat_powers(x, T::from_f64(50.0), T::from_f64(30.0))
        );
        scalar!(
            secondary_spectrum,
            lens::secondary_spectrum(
                x,
                T::HALF,
                T::from_f64(50.0),
                T::from_f64(0.4),
                T::from_f64(30.0)
            )
        );
        save!(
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
        image!(system_image, cardinal::system_image(m, x));
        mat!(
            matrix_from_cardinal,
            cardinal::matrix_from_cardinal(x, T::from_f64(0.1), T::from_f64(0.2), one, one)
        );
        seidel!(
            surface_seidel,
            seidel::surface_seidel(x, one, T::from_f64(1.5), r, r)
        );
        seidel!(stop_shift_seidel, seidel::stop_shift_seidel(sums, x));
        seidel!(
            thin_lens_seidel,
            seidel::thin_lens_seidel(x, T::from_f64(1.5), T::HALF, T::HALF, small, small)
        );
        scalar!(best_form_shape, seidel::best_form_shape(x, T::HALF));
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
