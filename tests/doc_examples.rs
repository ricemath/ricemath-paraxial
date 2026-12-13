//! README examples and the documentation and package metadata contracts.

#[cfg(test)]
mod common;

use std::cell::RefCell;

thread_local! {
    /// The text that the README examples print in this test thread.
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Prints into the buffer `OUTPUT` instead of standard output, so that a test can read the text.
/// It hides `println!` for the rest of this file only.
macro_rules! println {
    ($($arg:tt)*) => {{
        let text = format!($($arg)*);
        OUTPUT.with(|out| {
            let mut out = out.borrow_mut();
            out.push_str(&text);
            out.push('\n');
        })
    }};
}

fn clear_output() {
    OUTPUT.with(|out| out.borrow_mut().clear());
}

fn take_output() -> String {
    OUTPUT.with(|out| out.borrow().clone())
}

const BASE_URL: &str = "https://github.com/ricemath/ricemath-paraxial/blob/main/";

// BEGIN GENERATED EXAMPLES
fn example_quick_start_result() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{Ray, propagation, system_matrix, thin_lens, trace_ray};
    fn main() -> Result<(), ricemath_paraxial::Error> {
        // Use metres throughout; the ray starts 2 mm above the axis.
        let focal_length = 0.1_f64;
        let lens = thin_lens(focal_length)?;
        let space = propagation(focal_length)?;
        // Elements appear in the order encountered by light.
        let system = system_matrix(&[lens, space])?;
        let image_ray = trace_ray(system, Ray::new(0.002, 0.0))?;
        println!("{image_ray:?}");
        Ok(())
    }
    // END
    main()?;
    Ok(take_output())
}

fn example_quick_start_error() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::thin_lens;
    fn main() {
        // A focal length of 0 is not valid.
        match thin_lens(0.0_f64) {
            Ok(matrix) => println!("{matrix:?}"),
            Err(error) => println!("error: {error}"),
        }
    }
    // END
    main();
    Ok(take_output())
}

fn example_propagation() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::propagation;
    let m = propagation(0.5_f64)?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_thin_lens() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::thin_lens;
    let m = thin_lens(0.1_f64)?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_curved_mirror() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::curved_mirror;
    let m = curved_mirror(0.5_f64)?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_curved_interface() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::curved_interface;
    let m = curved_interface(10.0_f64, 1.0, 1.5)?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_compose() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{compose, propagation, thin_lens};
    let lens = thin_lens(0.1_f64)?;
    let gap = propagation(0.05)?;
    let m = compose(gap, lens)?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_grin_medium() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::matrix::grin_medium;
    let m = grin_medium(0.01_f64, 20.0)?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_matrix_power() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::propagation;
    use ricemath_paraxial::matrix::matrix_power;
    let one_pass = propagation(0.1_f64)?;
    let m = matrix_power(one_pass, 3)?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_system_matrix() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{propagation, system_matrix, thin_lens};
    let lens = thin_lens(0.1_f64)?;
    let gap = propagation(0.05)?;
    let m = system_matrix(&[lens, gap])?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_trace_ray() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{Ray, thin_lens, trace_ray};
    let lens = thin_lens(0.1_f64)?;
    let after = trace_ray(lens, Ray::new(0.002, 0.01))?;
    println!("{after:?}");
    // END
    Ok(take_output())
}

fn example_real_refract() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::Ray;
    use ricemath_paraxial::matrix::real_refract;
    let ray = Ray::new(0.01_f64, 0.1);
    let after = real_refract(10.0, 1.0, 1.5, ray)?;
    println!("{after:?}");
    // END
    Ok(take_output())
}

fn example_real_transfer() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::Ray;
    use ricemath_paraxial::matrix::real_transfer;
    let ray = Ray::new(0.01_f64, 0.1);
    let after = real_transfer(0.1, ray)?;
    println!("{after:?}");
    // END
    Ok(take_output())
}

fn example_determinant() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{determinant, thin_lens};
    let lens = thin_lens(0.1_f64)?;
    let d = determinant(lens)?;
    println!("{d:?}");
    // END
    Ok(take_output())
}

fn example_rayleigh_range() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::rayleigh_range;
    let z_r = rayleigh_range(0.5e-3_f64, 633e-9, 1.0)?;
    println!("{z_r:?}");
    // END
    Ok(take_output())
}

fn example_beam_radius() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::beam_radius;
    let w = beam_radius(0.5e-3_f64, 1.24, 2.0)?;
    println!("{w:?}");
    // END
    Ok(take_output())
}

fn example_wavefront_curvature() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::wavefront_curvature;
    let c = wavefront_curvature(1.24_f64, 2.0)?;
    println!("{c:?}");
    // END
    Ok(take_output())
}

fn example_gouy_phase() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::gouy_phase;
    let phase = gouy_phase(1.24_f64, 2.0)?;
    println!("{phase:?}");
    // END
    Ok(take_output())
}

fn example_divergence_half_angle() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::divergence_half_angle;
    let theta = divergence_half_angle(0.5e-3_f64, 633e-9, 1.0)?;
    println!("{theta:?}");
    // END
    Ok(take_output())
}

fn example_waist_from_beam() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::waist_from_beam;
    let waist = waist_from_beam(1.0e-3_f64, 0.5, 633e-9, 1.0)?;
    println!("{waist:?}");
    // END
    Ok(take_output())
}

fn example_rayleigh_range_m2() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::gaussian::rayleigh_range_m2;
    let z_r = rayleigh_range_m2(0.5e-3_f64, 633e-9, 1.0, 1.3)?;
    println!("{z_r:?}");
    // END
    Ok(take_output())
}

fn example_divergence_half_angle_m2() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::gaussian::divergence_half_angle_m2;
    let theta = divergence_half_angle_m2(0.5e-3_f64, 633e-9, 1.0, 1.3)?;
    println!("{theta:?}");
    // END
    Ok(take_output())
}

fn example_gouy_phase_hermite_gauss() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::gaussian::gouy_phase_hermite_gauss;
    let phase = gouy_phase_hermite_gauss(1.24_f64, 2.0, 1, 0)?;
    println!("{phase:?}");
    // END
    Ok(take_output())
}

fn example_gouy_phase_laguerre_gauss() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::gaussian::gouy_phase_laguerre_gauss;
    let phase = gouy_phase_laguerre_gauss(1.24_f64, 2.0, 0, 1)?;
    println!("{phase:?}");
    // END
    Ok(take_output())
}

fn example_transform_q() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{Complex, thin_lens, transform_q};
    let lens = thin_lens(0.1_f64)?;
    let q = Complex::new(-0.5, 1.24);
    let q_after = transform_q(lens, q)?;
    println!("{q_after:?}");
    // END
    Ok(take_output())
}

fn example_waist_after_system() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{Waist, propagation, system_matrix, thin_lens, waist_after_system};
    let gap = propagation(0.5_f64)?;
    let lens = thin_lens(0.2)?;
    let m = system_matrix(&[gap, lens])?;
    let waist = waist_after_system(m, Waist::new(0.5e-3, 0.0), 633e-9, 1.0, 1.0)?;
    println!("{waist:?}");
    // END
    Ok(take_output())
}

fn example_mode_overlap() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::Complex;
    use ricemath_paraxial::beam::mode_overlap;
    let q1 = Complex::new(0.0_f64, 1.24);
    let q2 = Complex::new(0.3, 1.0);
    let overlap = mode_overlap(q1, q2)?;
    println!("{overlap:?}");
    // END
    Ok(take_output())
}

fn example_mode_matching_distances() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::beam::mode_matching_distances;
    let (d_in, d_out) = mode_matching_distances(0.2e-3_f64, 0.5e-3, 1.0, 633e-9, 1.0)?;
    println!("{d_in:?} {d_out:?}");
    // END
    Ok(take_output())
}

fn example_g_parameter() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::g_parameter;
    let g = g_parameter(0.3_f64, 1.0)?;
    println!("{g:?}");
    // END
    Ok(take_output())
}

fn example_cavity_waist() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::cavity_waist;
    let waist = cavity_waist(0.3_f64, 1.0, 1.0, 1064e-9)?;
    println!("{waist:?}");
    // END
    Ok(take_output())
}

fn example_mirror_spot_radii() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::mirror_spot_radii;
    let (w1, w2) = mirror_spot_radii(0.3_f64, 1.0, 1.0, 1064e-9)?;
    println!("{w1:?} {w2:?}");
    // END
    Ok(take_output())
}

fn example_gouy_phase_one_pass() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::gouy_phase_one_pass;
    let phase = gouy_phase_one_pass(0.3_f64, 1.0, 1.0)?;
    println!("{phase:?}");
    // END
    Ok(take_output())
}

fn example_round_trip_stability() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
    use ricemath_paraxial::cavity::round_trip_stability;
    let gap = propagation(0.3_f64)?;
    let mirror = curved_mirror(1.0)?;
    let round_trip = system_matrix(&[gap, mirror, gap, mirror])?;
    let s = round_trip_stability(round_trip)?;
    println!("{s:?}");
    // END
    Ok(take_output())
}

fn example_round_trip_q() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
    use ricemath_paraxial::cavity::round_trip_q;
    let gap = propagation(0.3_f64)?;
    let mirror = curved_mirror(1.0)?;
    let round_trip = system_matrix(&[gap, mirror, gap, mirror])?;
    let q = round_trip_q(round_trip)?;
    println!("{q:?}");
    // END
    Ok(take_output())
}

fn example_round_trip_gouy() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
    use ricemath_paraxial::cavity::round_trip_gouy;
    let gap = propagation(0.3_f64)?;
    let mirror = curved_mirror(1.0)?;
    let round_trip = system_matrix(&[gap, mirror, gap, mirror])?;
    let phase = round_trip_gouy(round_trip)?;
    println!("{phase:?}");
    // END
    Ok(take_output())
}

fn example_thick_lens_matrix() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::thick_lens_matrix;
    let m = thick_lens_matrix(10.0_f64, -10.0, 0.005, 1.5, 1.0)?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_thick_lens_focal_length() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::thick_lens_focal_length;
    let f = thick_lens_focal_length(10.0_f64, -10.0, 0.005, 1.5, 1.0)?;
    println!("{f:?}");
    // END
    Ok(take_output())
}

fn example_thin_lens_image() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::thin_lens_image;
    let image = thin_lens_image(0.1_f64, 0.3)?;
    println!("{image:?}");
    // END
    Ok(take_output())
}

fn example_abbe_number() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::lens::abbe_number;
    let v = abbe_number(1.52_f64, 1.526, 1.517)?;
    println!("{v:?}");
    // END
    Ok(take_output())
}

fn example_partial_dispersion() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::lens::partial_dispersion;
    let p = partial_dispersion(1.524_f64, 1.518, 1.526, 1.517)?;
    println!("{p:?}");
    // END
    Ok(take_output())
}

fn example_axial_colour() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::lens::axial_colour;
    let shift = axial_colour(0.1_f64, 64.0)?;
    println!("{shift:?}");
    // END
    Ok(take_output())
}

fn example_achromat_powers() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::lens::achromat_powers;
    let (p1, p2) = achromat_powers(10.0_f64, 64.0, 36.0)?;
    println!("{p1:?} {p2:?}");
    // END
    Ok(take_output())
}

fn example_secondary_spectrum() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::lens::secondary_spectrum;
    let shift = secondary_spectrum(0.1_f64, 0.53, 64.0, 0.58, 36.0)?;
    println!("{shift:?}");
    // END
    Ok(take_output())
}

fn example_cardinal_points() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{cardinal_points, thick_lens_matrix};
    let m = thick_lens_matrix(10.0_f64, -10.0, 0.005, 1.5, 1.0)?;
    let points = cardinal_points(m, 1.0, 1.0)?;
    println!("{points:?}");
    // END
    Ok(take_output())
}

fn example_system_image() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::thin_lens;
    use ricemath_paraxial::cardinal::system_image;
    let m = thin_lens(0.1_f64)?;
    let image = system_image(m, 0.3)?;
    println!("{image:?}");
    // END
    Ok(take_output())
}

fn example_matrix_from_cardinal() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::cardinal::matrix_from_cardinal;
    let m = matrix_from_cardinal(10.0_f64, 0.0, 0.0, 1.0, 1.0)?;
    println!("{m:?}");
    // END
    Ok(take_output())
}

fn example_surface_seidel() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{Ray, surface_seidel};
    let marginal = Ray::new(0.01_f64, 0.0);
    let chief = Ray::new(0.002, 0.05);
    let sums = surface_seidel(10.0, 1.0, 1.5, marginal, chief)?;
    println!("{sums:?}");
    // END
    Ok(take_output())
}

fn example_system_seidel() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::Ray;
    use ricemath_paraxial::seidel::system_seidel;
    let marginal = Ray::new(0.01_f64, 0.0);
    let chief = Ray::new(0.002, 0.05);
    let sums = system_seidel(&[10.0, -10.0], &[1.5, 1.0], &[0.005, 0.1], marginal, chief)?;
    println!("{sums:?}");
    // END
    Ok(take_output())
}

fn example_stop_shift_seidel() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::{Ray, surface_seidel};
    use ricemath_paraxial::seidel::stop_shift_seidel;
    let marginal = Ray::new(0.01_f64, 0.0);
    let chief = Ray::new(0.002, 0.05);
    let sums = surface_seidel(10.0, 1.0, 1.5, marginal, chief)?;
    let moved = stop_shift_seidel(sums, 0.1)?;
    println!("{moved:?}");
    // END
    Ok(take_output())
}

fn example_thin_lens_seidel() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::seidel::thin_lens_seidel;
    let sums = thin_lens_seidel(10.0_f64, 1.5, 0.0, 0.0, 0.01, 0.001)?;
    println!("{sums:?}");
    // END
    Ok(take_output())
}

fn example_best_form_shape() -> Result<String, ricemath_paraxial::Error> {
    clear_output();
    // BEGIN
    use ricemath_paraxial::seidel::best_form_shape;
    let shape = best_form_shape(1.5_f64, 0.0)?;
    println!("{shape:?}");
    // END
    Ok(take_output())
}

/// The examples of the README, by name, in README order.
type Example = (&'static str, fn() -> Result<String, ricemath_paraxial::Error>);
const EXAMPLES: &[Example] = &[
    ("quick_start_result", example_quick_start_result),
    ("quick_start_error", example_quick_start_error),
    ("propagation", example_propagation),
    ("thin_lens", example_thin_lens),
    ("curved_mirror", example_curved_mirror),
    ("curved_interface", example_curved_interface),
    ("compose", example_compose),
    ("grin_medium", example_grin_medium),
    ("matrix_power", example_matrix_power),
    ("system_matrix", example_system_matrix),
    ("trace_ray", example_trace_ray),
    ("real_refract", example_real_refract),
    ("real_transfer", example_real_transfer),
    ("determinant", example_determinant),
    ("rayleigh_range", example_rayleigh_range),
    ("beam_radius", example_beam_radius),
    ("wavefront_curvature", example_wavefront_curvature),
    ("gouy_phase", example_gouy_phase),
    ("divergence_half_angle", example_divergence_half_angle),
    ("waist_from_beam", example_waist_from_beam),
    ("rayleigh_range_m2", example_rayleigh_range_m2),
    ("divergence_half_angle_m2", example_divergence_half_angle_m2),
    ("gouy_phase_hermite_gauss", example_gouy_phase_hermite_gauss),
    ("gouy_phase_laguerre_gauss", example_gouy_phase_laguerre_gauss),
    ("transform_q", example_transform_q),
    ("waist_after_system", example_waist_after_system),
    ("mode_overlap", example_mode_overlap),
    ("mode_matching_distances", example_mode_matching_distances),
    ("g_parameter", example_g_parameter),
    ("cavity_waist", example_cavity_waist),
    ("mirror_spot_radii", example_mirror_spot_radii),
    ("gouy_phase_one_pass", example_gouy_phase_one_pass),
    ("round_trip_stability", example_round_trip_stability),
    ("round_trip_q", example_round_trip_q),
    ("round_trip_gouy", example_round_trip_gouy),
    ("thick_lens_matrix", example_thick_lens_matrix),
    ("thick_lens_focal_length", example_thick_lens_focal_length),
    ("thin_lens_image", example_thin_lens_image),
    ("abbe_number", example_abbe_number),
    ("partial_dispersion", example_partial_dispersion),
    ("axial_colour", example_axial_colour),
    ("achromat_powers", example_achromat_powers),
    ("secondary_spectrum", example_secondary_spectrum),
    ("cardinal_points", example_cardinal_points),
    ("system_image", example_system_image),
    ("matrix_from_cardinal", example_matrix_from_cardinal),
    ("surface_seidel", example_surface_seidel),
    ("system_seidel", example_system_seidel),
    ("stop_shift_seidel", example_stop_shift_seidel),
    ("thin_lens_seidel", example_thin_lens_seidel),
    ("best_form_shape", example_best_form_shape),
];
// END GENERATED EXAMPLES

/// Removes `indent` spaces from the start of each line.
fn dedent(text: &str, indent: usize) -> String {
    text.lines()
        .map(|line| line.get(indent..).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text of the generated example `name` of this file, between its two markers.
fn example_source(name: &str) -> String {
    let source = include_str!("doc_examples.rs");
    let start = source.split_once(&format!("fn example_{name}()")).unwrap().1;
    let body = start.split_once("// BEGIN\n").unwrap().1;
    let body = body.split_once("    // END").unwrap().0;
    dedent(body.trim_end(), 4)
}

/// The first fenced block of kind `kind` after the text `after` in the README section `heading`.
fn readme_block(readme: &str, heading: &str, after: &str, kind: &str) -> String {
    let section = readme.split_once(heading).unwrap_or_else(|| panic!("no {heading}")).1;
    let section = section.split("\n#").next().unwrap();
    let rest = section.split_once(after).unwrap_or_else(|| panic!("no {after} in {heading}")).1;
    let block = rest
        .split_once(&format!("```{kind}\n"))
        .unwrap_or_else(|| panic!("no {kind} block in {heading}"))
        .1;
    block.split("```").next().unwrap().trim_end().to_string()
}

/// Given each README example, when it runs, then it gives the printed result that follows it.
#[test]
fn readme_examples_run_and_print_the_result_that_follows_them() {
    let readme = include_str!("../README.md");
    assert_eq!(EXAMPLES.len(), 51);
    for (name, run) in EXAMPLES {
        let quick = name.starts_with("quick_start");
        let (heading, code_after) = match *name {
            "quick_start_result" => ("\n## Quick start".to_string(), "gets a result"),
            "quick_start_error" => ("\n## Quick start".to_string(), "shows an error"),
            _ => (format!("\n### `{name}`"), "**Example:**"),
        };
        let indent = if quick { 0 } else { 2 };
        let code = dedent(&readme_block(readme, &heading, code_after, "rust"), indent);
        assert_eq!(code, example_source(name), "README code of {name}");
        let printed = dedent(&readme_block(readme, &heading, code_after, "text"), indent);
        let got = run().unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(printed, got.trim_end(), "README output of {name}");
    }
}

/// Given the README, when compared with the public functions, then each has its own full section.
#[test]
fn readme_has_sections_and_a_section_for_every_public_function() {
    let readme = include_str!("../README.md");
    let headings = [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Errors",
        "\n## Number types",
        "\n## Accuracy",
        "\n## Sources",
        "\n## Release notes",
        "\n## Help",
    ];
    let mut rest = readme;
    for heading in headings {
        rest = rest.split_once(heading).unwrap_or_else(|| panic!("{heading}")).1;
    }
    let mut count = 0;
    for file in ["beam", "cardinal", "cavity", "gaussian", "lens", "matrix", "seidel"] {
        let path = format!("{}/src/{file}.rs", env!("CARGO_MANIFEST_DIR"));
        let source = std::fs::read_to_string(path).unwrap();
        for part in source.split("\npub fn ").skip(1) {
            let name = part.split('<').next().unwrap();
            let section = readme
                .split_once(&format!("\n### `{name}`\n"))
                .unwrap_or_else(|| panic!("no section {name}"))
                .1;
            let section = section.split("\n### ").next().unwrap();
            for field in [
                "**In plain words:**",
                "- **Call:**",
                "- **Inputs:**",
                "| Name | Type | Unit | Meaning | Limits |",
                "- **Result:**",
                "- **Errors:**",
                "- **Example:**",
                "- **Method:**",
            ] {
                assert!(section.contains(field), "{name}: missing {field}");
            }
            assert!(readme.contains(&format!("[`{name}`](#{name})")), "{name}: no index link");
            count += 1;
        }
    }
    assert_eq!(count, 49);
}

#[test]
fn dump_readme_outputs() {
    let mut text = String::from("{");
    for (name, run) in EXAMPLES {
        let got = match run() {
            Ok(s) => s,
            Err(e) => format!("ERROR {e}"),
        };
        text.push_str(&format!("{:?}:{:?},", name, got.trim_end()));
    }
    text.push_str("\"end\":\"\"}");
    std::fs::write("/tmp/pxr_c8436f/out.json", text).unwrap();
}

/// Runs the first Rust block of `docs/guide/trace-rays-through-abcd-matrices.md`.
#[test]
fn trace_rays_through_abcd_matrices_block_1() -> Result<(), ricemath_paraxial::Error> {
    use ricemath_paraxial::{Ray, determinant, propagation, system_matrix, thin_lens, trace_ray};
    let f = 0.1_f64; // focal length, m
    let m = system_matrix(&[thin_lens(f)?, propagation(f)?])?;
    let out = trace_ray(m, Ray::new(0.002, 0.0))?; // height m, slope rad
    println!("height = {} m, slope = {} rad", out.height, out.slope);
    println!("determinant = {}", determinant(m)?);
    assert!(out.height.abs() < 1e-18);
    Ok(())
}

/// Runs the first Rust block of `docs/guide/gaussian-beam-radius-and-curvature.md`.
#[test]
fn gaussian_beam_radius_and_curvature_block_1() -> Result<(), ricemath_paraxial::Error> {
    use ricemath_paraxial::{beam_radius, divergence_half_angle, gouy_phase, rayleigh_range};
    use ricemath_paraxial::{waist_from_beam, wavefront_curvature};
    let (w0, wavelength, index) = (0.001_f64, 1e-6, 1.0); // m, vacuum m, none
    let z = 2.0; // m from the waist
    let zr = rayleigh_range(w0, wavelength, index)?;
    let w = beam_radius(w0, zr, z)?;
    let curvature = wavefront_curvature(zr, z)?;
    println!("zR = {zr} m, w = {w} m, 1/R = {curvature} 1/m");
    println!("Gouy phase = {} rad", gouy_phase(zr, z)?);
    let angle = divergence_half_angle(w0, wavelength, index)?;
    println!("half-angle = {angle} rad");
    let waist = waist_from_beam(w, curvature, wavelength, index)?;
    println!("waist radius = {} m at {} m", waist.radius, waist.position);
    assert!((waist.radius - w0).abs() < 1e-12 && (waist.position + z).abs() < 1e-9);
    Ok(())
}

/// Runs the first Rust block of `docs/guide/gaussian-beam-through-optical-system.md`.
#[test]
fn gaussian_beam_through_optical_system_block_1() -> Result<(), ricemath_paraxial::Error> {
    use ricemath_paraxial::waist_after_system;
    use ricemath_paraxial::{Complex, Waist, rayleigh_range, thin_lens, transform_q};
    let (w0, wavelength) = (0.001_f64, 1e-6); // m, vacuum m
    let lens = thin_lens(0.1)?; // focal length, m
    let input = Waist::new(w0, 0.0); // waist at the lens
    let out = waist_after_system(lens, input, wavelength, 1.0, 1.0)?;
    println!("waist radius = {} m at {} m", out.radius, out.position);
    let zr = rayleigh_range(w0, wavelength, 1.0)?;
    let q = transform_q(lens, Complex::new(0.0, zr))?;
    println!("q = {} + {}i m", q.re, q.im);
    assert!(out.radius < w0 && out.position > 0.0);
    assert!((q.re + out.position).abs() < 1e-12);
    Ok(())
}

/// Runs the first Rust block of `docs/guide/two-mirror-laser-cavity-modes.md`.
#[test]
fn two_mirror_laser_cavity_modes_block_1() -> Result<(), ricemath_paraxial::Error> {
    use ricemath_paraxial::{cavity_waist, g_parameter, gouy_phase_one_pass, mirror_spot_radii};
    let (length, wavelength) = (0.5_f64, 1e-6); // m, m
    let (c1, c2) = (1.0, 1.0); // 1/m (radius 1 m, concave)
    let g1 = g_parameter(length, c1)?;
    let g2 = g_parameter(length, c2)?;
    println!("g1 = {g1}, g2 = {g2}");
    let waist = cavity_waist(length, c1, c2, wavelength)?;
    println!("waist = {} m at {} m", waist.radius, waist.position);
    let (w1, w2) = mirror_spot_radii(length, c1, c2, wavelength)?;
    println!("spot radii = {w1} m, {w2} m");
    let phase = gouy_phase_one_pass(length, c1, c2)?;
    println!("Gouy phase = {phase} rad");
    assert!((waist.position - length / 2.0).abs() < 1e-12);
    assert!((w1 - w2).abs() < 1e-12 && w1 > waist.radius);
    Ok(())
}

/// Given each guide page, when its Rust blocks are read, then each one equals its test body.
#[test]
fn guide_blocks_match_their_tests() {
    let source = include_str!("doc_examples.rs");
    let trimmed = |text: &str| text.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    for (page, text) in [
        (
            "trace_rays_through_abcd_matrices",
            include_str!("../docs/guide/trace-rays-through-abcd-matrices.md"),
        ),
        (
            "gaussian_beam_radius_and_curvature",
            include_str!("../docs/guide/gaussian-beam-radius-and-curvature.md"),
        ),
        (
            "gaussian_beam_through_optical_system",
            include_str!("../docs/guide/gaussian-beam-through-optical-system.md"),
        ),
        (
            "two_mirror_laser_cavity_modes",
            include_str!("../docs/guide/two-mirror-laser-cavity-modes.md"),
        ),
        (
            "lens_images_and_cardinal_points",
            include_str!("../docs/guide/lens-images-and-cardinal-points.md"),
        ),
        (
            "seidel_surface_aberration_sums",
            include_str!("../docs/guide/seidel-surface-aberration-sums.md"),
        ),
    ] {
        for (index, block) in text.split("```rust\n").skip(1).enumerate() {
            let name = format!("fn {page}_block_{}()", index + 1);
            let body = source.split_once(&name).unwrap().1;
            let body = body.split_once('{').unwrap().1.split("\n}").next().unwrap();
            let block = block.split("```").next().unwrap();
            assert_eq!(trimmed(block.trim()), trimmed(body).trim(), "{name}");
        }
    }
}

fn string_value<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("{key} = \"")))
        .unwrap()
        .strip_suffix('"')
        .unwrap()
}

fn list_values<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("{key} = [")))
        .unwrap()
        .strip_suffix(']')
        .unwrap()
        .split(',')
        .map(|value| value.trim().trim_matches('"'))
        .collect()
}

/// Given package metadata, when inspected, then search fields satisfy the requested limits.
#[test]
fn package_and_repository_search_metadata() {
    let cargo = include_str!("../Cargo.toml");
    assert!(string_value(cargo, "description").len() <= 200);
    let keywords = list_values(cargo, "keywords");
    assert!((1..=5).contains(&keywords.len()));
    for keyword in keywords {
        assert!(keyword.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'));
    }
    for category in list_values(cargo, "categories") {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
    let metadata =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/metadata.toml"))
            .unwrap();
    assert!(string_value(&metadata, "description").len() <= 350);
    let topics = list_values(&metadata, "topics");
    assert!((1..=20).contains(&topics.len()));
    for topic in topics {
        assert!(topic.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'));
    }
    assert!((10..=20).contains(&list_values(&metadata, "search_phrases").len()));
}

/// Given README and guide links, when followed, then each target exists in the repository.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path()),
    );
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let target = target.strip_prefix(BASE_URL).unwrap_or(target);
            if target.starts_with("https://") {
                continue; // The Languages line points at pages of other languages.
            }
            let target = target.split('#').next().unwrap();
            let resolved = page.parent().unwrap().join(target);
            assert!(resolved.exists(), "{}: {target}", page.display());
            assert!(resolved.canonicalize().unwrap().starts_with(root));
        }
    }
}

/// Given the README task groups, when consulting the index, then every group has a guide entry.
#[test]
fn guide_index_covers_readme_tasks_and_questions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    let mut count = 0;
    for link in readme.split(&format!("]({BASE_URL}docs/guide/")).skip(1) {
        let target = link.split(')').next().unwrap();
        if target != "index.md" {
            assert!(index.contains(&format!("]({target})")), "{target}");
            count += 1;
        }
    }
    assert_eq!(count, 6);
}

/// Runs the first Rust block of `docs/guide/lens-images-and-cardinal-points.md`.
#[test]
fn lens_images_and_cardinal_points_block_1() -> Result<(), ricemath_paraxial::Error> {
    use ricemath_paraxial::{Error, thin_lens_image};
    use ricemath_paraxial::{cardinal_points, thick_lens_focal_length, thick_lens_matrix};
    let (c1, c2, thickness) = (10.0_f64, -10.0, 0.005); // 1/m, 1/m, m
    let (glass, medium) = (1.5, 1.0); // refractive indices
    let matrix = thick_lens_matrix(c1, c2, thickness, glass, medium)?;
    let focal = thick_lens_focal_length(c1, c2, thickness, glass, medium)?;
    let points = cardinal_points(matrix, medium, medium)?;
    println!(
        "effective focal length = {focal} m, power = {} 1/m",
        points.power
    );
    println!("back focal coordinate = {} m", points.back_focal_point);
    assert!((points.back_focal_point - points.back_principal_point - focal).abs() < 1e-12);
    // A separate thin lens: object distance is positive before the lens.
    let image = thin_lens_image(0.1_f64, 0.2)?;
    println!(
        "image distance = {} m, magnification = {}",
        image.distance, image.magnification
    );
    assert!((image.distance - 0.2).abs() < 1e-12);
    assert!((image.magnification + 1.0).abs() < 1e-12);
    assert!(matches!(
        thin_lens_image(0.1_f64, 0.1),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

/// Runs the first Rust block of `docs/guide/seidel-surface-aberration-sums.md`.
#[test]
fn seidel_surface_aberration_sums_block_1() -> Result<(), ricemath_paraxial::Error> {
    use ricemath_paraxial::{Error, Ray, surface_seidel};
    let marginal = Ray::new(0.002_f64, 0.0); // height m, slope dy/dz
    let chief = Ray::new(0.0, 0.01); // height m, slope dy/dz
    let sums = surface_seidel(10.0, 1.0, 1.5, marginal, chief)?; // 1/m, indices
    println!("spherical = {} m, coma = {} m", sums.spherical, sums.coma);
    println!(
        "astigmatism = {} m, Petzval = {} m",
        sums.astigmatism, sums.petzval
    );
    println!("distortion = {} m", sums.distortion);
    // An interface with equal indices contributes no aberration.
    let equal = surface_seidel(10.0, 1.0, 1.0, marginal, chief)?;
    assert!(equal.spherical.abs() <= 0.0 && equal.coma.abs() <= 0.0);
    assert!(equal.astigmatism.abs() <= 0.0 && equal.petzval.abs() <= 0.0);
    assert!(equal.distortion.abs() <= 0.0);
    assert!(matches!(
        surface_seidel(10.0, 0.0, 1.5, marginal, chief),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}
