//! README examples and the documentation and package metadata contracts.

#[cfg(test)]
mod common;

/// Given a parallel ray, when a lens is followed by its focal distance, then it meets the axis.
#[test]
fn readme_block_1() -> Result<(), ricemath_paraxial::Error> {
    use ricemath_paraxial::{Ray, propagation, system_matrix, thin_lens, trace_ray};
    // Use metres throughout; the ray starts 2 mm above the axis.
    let focal_length = 0.1_f64;
    let lens = thin_lens(focal_length)?;
    let space = propagation(focal_length)?;
    // Elements appear in the order encountered by light.
    let system = system_matrix(&[lens, space])?;
    let image_ray = trace_ray(system, Ray::new(0.002, 0.0))?;
    assert!(image_ray.height.abs() < 1e-18);
    Ok(())
}

/// Given the README, when inspected, then every root function and runnable block is covered.
#[test]
fn readme_has_sections_root_functions_and_matching_examples() {
    let readme = include_str!("../README.md");
    let headings = [
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
        "## Citations and licence",
    ];
    let mut rest = readme;
    for heading in headings {
        rest = rest.split_once(heading).unwrap().1;
    }
    let root = include_str!("../src/lib.rs");
    let mut count = 0;
    for export in root.split("pub use ").skip(1) {
        let (module, names) = export.split_once("::{").unwrap_or(("", ""));
        if !matches!(
            module,
            "beam" | "cardinal" | "cavity" | "gaussian" | "lens" | "matrix" | "seidel"
        ) {
            continue;
        }
        for name in names.split('}').next().unwrap().split(',') {
            let name = name.trim();
            if !name.is_empty() {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
                count += 1;
            }
        }
    }
    // The single-name exports use module::function rather than braces.
    for name in ["cardinal_points", "surface_seidel"] {
        assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
        count += 1;
    }
    assert_eq!(count, 25);
    let examples: Vec<_> = readme
        .split("```rust\n")
        .skip(1)
        .map(|block| block.split("```").next().unwrap().trim())
        .collect();
    assert_eq!(examples.len(), 1);
    let source = include_str!("doc_examples.rs");
    let body = source.split_once("fn readme_block_1()").unwrap().1;
    let body = body.split_once('{').unwrap().1.split("\n}").next().unwrap();
    let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    assert_eq!(examples.first().unwrap(), &body.trim());
    assert_eq!(body.trim().lines().count(), 10);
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
    for link in readme.split("](docs/guide/").skip(1) {
        let target = link.split(')').next().unwrap();
        if target != "index.md" {
            assert!(index.contains(&format!("]({target})")), "{target}");
        }
    }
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

// GENERATED-README-EXAMPLES-START
mod readme_copies {
    use std::cell::RefCell;

    thread_local! {
        static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// Collect the printed lines of an example instead of printing them.
    macro_rules! println {
        ($($arg:tt)*) => {
            OUT.with(|out| out.borrow_mut().push(format!($($arg)*)))
        };
    }

    /// The tested copy of the README example `quick_result`.
    pub(super) fn quick_result() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::thin_lens_image;

        // A lens of focal length 0.1 m and an object 0.2 m in front of it.
        let image = thin_lens_image(0.1_f64, 0.2)?;
        println!("{image:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `quick_error`.
    pub(super) fn quick_error() {
        // begin
        use ricemath_paraxial::thin_lens;

        // A focal length of 0 is not valid.
        match thin_lens(0.0_f64) {
            Ok(matrix) => println!("{matrix:?}"),
            Err(error) => println!("{error}"),
        }
        // end
    }

    /// The tested copy of the README example `propagation`.
    pub(super) fn propagation() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::propagation;
        let m = propagation(0.25_f64)?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `thin_lens`.
    pub(super) fn thin_lens() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::thin_lens;
        let m = thin_lens(0.5_f64)?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `curved_mirror`.
    pub(super) fn curved_mirror() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::curved_mirror;
        let m = curved_mirror(0.2_f64)?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `curved_interface`.
    pub(super) fn curved_interface() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::curved_interface;
        let m = curved_interface(0.05_f64, 1.0, 1.5)?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `compose`.
    pub(super) fn compose() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::{compose, propagation, thin_lens};
        let lens = thin_lens(0.1_f64)?;
        let gap = propagation(0.05)?;
        // The gap is second, because light meets the lens first.
        let m = compose(gap, lens)?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `grin_medium`.
    pub(super) fn grin_medium() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::matrix::grin_medium;
        let m = grin_medium(0.2_f64, 4.0)?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `matrix_power`.
    pub(super) fn matrix_power() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::RayMatrix;
        use ricemath_paraxial::matrix::matrix_power;
        let one_pass = RayMatrix::new(1.0_f64, 0.5, 0.0, 1.0);
        let m = matrix_power(one_pass, 4)?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `system_matrix`.
    pub(super) fn system_matrix() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::{propagation, system_matrix, thin_lens};
        let lens = thin_lens(0.1_f64)?;
        let space = propagation(0.1)?;
        let m = system_matrix(&[lens, space])?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `trace_ray`.
    pub(super) fn trace_ray() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::{Ray, propagation, system_matrix, thin_lens, trace_ray};
        let lens = thin_lens(0.1_f64)?;
        let space = propagation(0.1)?;
        let system = system_matrix(&[lens, space])?;
        // The ray starts 2 mm above the axis and is parallel to it.
        let ray = trace_ray(system, Ray::new(0.002, 0.0))?;
        println!("{ray:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `real_refract`.
    pub(super) fn real_refract() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::Ray;
        use ricemath_paraxial::matrix::real_refract;
        let ray = real_refract(0.05_f64, 1.0, 1.5, Ray::new(0.01, 0.02))?;
        println!("{ray:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `real_transfer`.
    pub(super) fn real_transfer() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::Ray;
        use ricemath_paraxial::matrix::real_transfer;
        let ray = real_transfer(0.1_f64, Ray::new(0.001, 0.05))?;
        println!("{ray:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `determinant`.
    pub(super) fn determinant() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::{curved_interface, determinant};
        let m = curved_interface(0.05_f64, 1.0, 1.5)?;
        let det = determinant(m)?;
        println!("{det}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `rayleigh_range`.
    pub(super) fn rayleigh_range() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::rayleigh_range;
        // A waist radius of 0.5 mm and a wavelength of 633 nm, in metres.
        let zr = rayleigh_range(0.5e-3_f64, 633e-9, 1.0)?;
        println!("{zr}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `beam_radius`.
    pub(super) fn beam_radius() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::beam_radius;
        let w = beam_radius(0.5e-3_f64, 1.24, 2.0)?;
        println!("{w}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `wavefront_curvature`.
    pub(super) fn wavefront_curvature() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::wavefront_curvature;
        let c = wavefront_curvature(1.24_f64, 2.0)?;
        println!("{c}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `gouy_phase`.
    pub(super) fn gouy_phase() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::gouy_phase;
        let phase = gouy_phase(1.24_f64, 2.0)?;
        println!("{phase}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `divergence_half_angle`.
    pub(super) fn divergence_half_angle() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::divergence_half_angle;
        let angle = divergence_half_angle(0.5e-3_f64, 633e-9, 1.0)?;
        println!("{angle}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `waist_from_beam`.
    pub(super) fn waist_from_beam() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::waist_from_beam;
        let waist = waist_from_beam(1.0e-3_f64, 0.5, 633e-9, 1.0)?;
        println!("{waist:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `rayleigh_range_m2`.
    pub(super) fn rayleigh_range_m2() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::gaussian::rayleigh_range_m2;
        let zr = rayleigh_range_m2(0.5e-3_f64, 633e-9, 1.0, 1.3)?;
        println!("{zr}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `divergence_half_angle_m2`.
    pub(super) fn divergence_half_angle_m2() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::gaussian::divergence_half_angle_m2;
        let angle = divergence_half_angle_m2(0.5e-3_f64, 633e-9, 1.0, 1.3)?;
        println!("{angle}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `gouy_phase_hermite_gauss`.
    pub(super) fn gouy_phase_hermite_gauss() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::gaussian::gouy_phase_hermite_gauss;
        let phase = gouy_phase_hermite_gauss(1.24_f64, 2.0, 1, 0)?;
        println!("{phase}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `gouy_phase_laguerre_gauss`.
    pub(super) fn gouy_phase_laguerre_gauss() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::gaussian::gouy_phase_laguerre_gauss;
        let phase = gouy_phase_laguerre_gauss(1.24_f64, 2.0, 1, 2)?;
        println!("{phase}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `transform_q`.
    pub(super) fn transform_q() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::{Complex, propagation, transform_q};
        // The beam has its waist at the start plane; its Rayleigh range is 1.24 m.
        let q = Complex::new(0.0_f64, 1.24);
        let m = propagation(1.0)?;
        let q_out = transform_q(m, q)?;
        println!("{q_out:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `waist_after_system`.
    pub(super) fn waist_after_system() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::{Waist, thin_lens, waist_after_system};
        let lens = thin_lens(0.5_f64)?;
        let waist = Waist::new(0.5e-3, -1.0);
        let out = waist_after_system(lens, waist, 633e-9, 1.0, 1.0)?;
        println!("{out:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `mode_overlap`.
    pub(super) fn mode_overlap() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::Complex;
        use ricemath_paraxial::beam::mode_overlap;
        let q1 = Complex::new(0.0_f64, 1.24);
        let q2 = Complex::new(0.3, 1.0);
        let overlap = mode_overlap(q1, q2)?;
        println!("{overlap}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `mode_matching_distances`.
    pub(super) fn mode_matching_distances() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::beam::mode_matching_distances;
        let (to_lens, from_lens) = mode_matching_distances(0.5e-3_f64, 1.0e-3, 5.0, 633e-9, 1.0)?;
        println!("{to_lens} {from_lens}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `g_parameter`.
    pub(super) fn g_parameter() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::g_parameter;
        let g = g_parameter(0.3_f64, 0.5)?;
        println!("{g}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `cavity_waist`.
    pub(super) fn cavity_waist() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::cavity_waist;
        let waist = cavity_waist(0.3_f64, 0.5, 0.5, 633e-9)?;
        println!("{waist:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `mirror_spot_radii`.
    pub(super) fn mirror_spot_radii() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::mirror_spot_radii;
        let (w1, w2) = mirror_spot_radii(0.3_f64, 0.5, 0.5, 633e-9)?;
        println!("{w1} {w2}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `gouy_phase_one_pass`.
    pub(super) fn gouy_phase_one_pass() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::gouy_phase_one_pass;
        let phase = gouy_phase_one_pass(0.3_f64, 0.5, 0.5)?;
        println!("{phase}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `round_trip_stability`.
    pub(super) fn round_trip_stability() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::cavity::round_trip_stability;
        use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
        let m = system_matrix(&[
            propagation(0.3_f64)?,
            curved_mirror(0.5)?,
            propagation(0.3)?,
            curved_mirror(0.5)?,
        ])?;
        let s = round_trip_stability(m)?;
        println!("{s}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `round_trip_q`.
    pub(super) fn round_trip_q() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::cavity::round_trip_q;
        use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
        let m = system_matrix(&[
            propagation(0.3_f64)?,
            curved_mirror(0.5)?,
            propagation(0.3)?,
            curved_mirror(0.5)?,
        ])?;
        let q = round_trip_q(m)?;
        println!("{q:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `round_trip_gouy`.
    pub(super) fn round_trip_gouy() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::cavity::round_trip_gouy;
        use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
        let m = system_matrix(&[
            propagation(0.3_f64)?,
            curved_mirror(0.5)?,
            propagation(0.3)?,
            curved_mirror(0.5)?,
        ])?;
        let phase = round_trip_gouy(m)?;
        println!("{phase}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `thick_lens_matrix`.
    pub(super) fn thick_lens_matrix() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::thick_lens_matrix;
        let m = thick_lens_matrix(0.05_f64, -0.05, 0.01, 1.5, 1.0)?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `thick_lens_focal_length`.
    pub(super) fn thick_lens_focal_length() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::thick_lens_focal_length;
        let f = thick_lens_focal_length(0.05_f64, -0.05, 0.01, 1.5, 1.0)?;
        println!("{f}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `thin_lens_image`.
    pub(super) fn thin_lens_image() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::thin_lens_image;
        // A lens of focal length 0.1 m and an object 0.2 m in front of it.
        let image = thin_lens_image(0.1_f64, 0.2)?;
        println!("{image:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `abbe_number`.
    pub(super) fn abbe_number() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::lens::abbe_number;
        let v = abbe_number(1.5168_f64, 1.5224, 1.5143)?;
        println!("{v}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `partial_dispersion`.
    pub(super) fn partial_dispersion() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::lens::partial_dispersion;
        let p = partial_dispersion(1.5308_f64, 1.5224, 1.5224, 1.5143)?;
        println!("{p}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `axial_colour`.
    pub(super) fn axial_colour() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::lens::axial_colour;
        let shift = axial_colour(0.1_f64, 64.0)?;
        println!("{shift}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `achromat_powers`.
    pub(super) fn achromat_powers() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::lens::achromat_powers;
        let (p1, p2) = achromat_powers(10.0_f64, 64.0, 36.0)?;
        println!("{p1} {p2}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `secondary_spectrum`.
    pub(super) fn secondary_spectrum() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::lens::secondary_spectrum;
        let shift = secondary_spectrum(0.1_f64, 0.54, 64.0, 0.57, 36.0)?;
        println!("{shift}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `cardinal_points`.
    pub(super) fn cardinal_points() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::{cardinal_points, thick_lens_matrix};
        let m = thick_lens_matrix(0.05_f64, -0.05, 0.01, 1.5, 1.0)?;
        let points = cardinal_points(m, 1.0, 1.0)?;
        println!("{points:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `system_image`.
    pub(super) fn system_image() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::cardinal::system_image;
        use ricemath_paraxial::thin_lens;
        let m = thin_lens(0.1_f64)?;
        let image = system_image(m, 0.2)?;
        println!("{image:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `matrix_from_cardinal`.
    pub(super) fn matrix_from_cardinal() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::cardinal::matrix_from_cardinal;
        let m = matrix_from_cardinal(10.0_f64, 0.0, 0.0, 1.0, 1.0)?;
        println!("{m:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `surface_seidel`.
    pub(super) fn surface_seidel() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::{Ray, surface_seidel};
        let marginal = Ray::new(0.01_f64, 0.0);
        let chief = Ray::new(0.005, -0.02);
        let sums = surface_seidel(0.05, 1.0, 1.5, marginal, chief)?;
        println!("{sums:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `system_seidel`.
    pub(super) fn system_seidel() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::Ray;
        use ricemath_paraxial::seidel::system_seidel;
        let marginal = Ray::new(0.01_f64, 0.0);
        let chief = Ray::new(0.005, -0.02);
        let sums = system_seidel(&[0.05, -0.05], &[1.0, 1.5, 1.0], &[0.01], marginal, chief)?;
        println!("{sums:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `stop_shift_seidel`.
    pub(super) fn stop_shift_seidel() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::seidel::stop_shift_seidel;
        use ricemath_paraxial::{Ray, surface_seidel};
        let marginal = Ray::new(0.01_f64, 0.0);
        let chief = Ray::new(0.005, -0.02);
        let sums = surface_seidel(0.05, 1.0, 1.5, marginal, chief)?;
        let shifted = stop_shift_seidel(sums, 0.2)?;
        println!("{shifted:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `thin_lens_seidel`.
    pub(super) fn thin_lens_seidel() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::seidel::thin_lens_seidel;
        let sums = thin_lens_seidel(10.0_f64, 1.5, 0.5, 0.2, 0.01, 0.001)?;
        println!("{sums:?}");
        // end
        Ok(())
    }

    /// The tested copy of the README example `best_form_shape`.
    pub(super) fn best_form_shape() -> Result<(), ricemath_paraxial::Error> {
        // begin
        use ricemath_paraxial::seidel::best_form_shape;
        let shape = best_form_shape(1.5_f64, 0.5)?;
        println!("{shape}");
        // end
        Ok(())
    }

    /// Run each copy in README order; give its name and its printed lines.
    pub(super) fn run_all() -> Vec<(&'static str, Result<String, ricemath_paraxial::Error>)> {
        let mut results = Vec::new();
        OUT.with(|out| out.borrow_mut().clear());
        let result = quick_result();
        results.push((
            "quick_result",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = {
            quick_error();
            Ok(())
        };
        results.push((
            "quick_error",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = propagation();
        results.push((
            "propagation",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = thin_lens();
        results.push((
            "thin_lens",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = curved_mirror();
        results.push((
            "curved_mirror",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = curved_interface();
        results.push((
            "curved_interface",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = compose();
        results.push((
            "compose",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = grin_medium();
        results.push((
            "grin_medium",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = matrix_power();
        results.push((
            "matrix_power",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = system_matrix();
        results.push((
            "system_matrix",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = trace_ray();
        results.push((
            "trace_ray",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = real_refract();
        results.push((
            "real_refract",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = real_transfer();
        results.push((
            "real_transfer",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = determinant();
        results.push((
            "determinant",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = rayleigh_range();
        results.push((
            "rayleigh_range",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = beam_radius();
        results.push((
            "beam_radius",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = wavefront_curvature();
        results.push((
            "wavefront_curvature",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = gouy_phase();
        results.push((
            "gouy_phase",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = divergence_half_angle();
        results.push((
            "divergence_half_angle",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = waist_from_beam();
        results.push((
            "waist_from_beam",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = rayleigh_range_m2();
        results.push((
            "rayleigh_range_m2",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = divergence_half_angle_m2();
        results.push((
            "divergence_half_angle_m2",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = gouy_phase_hermite_gauss();
        results.push((
            "gouy_phase_hermite_gauss",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = gouy_phase_laguerre_gauss();
        results.push((
            "gouy_phase_laguerre_gauss",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = transform_q();
        results.push((
            "transform_q",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = waist_after_system();
        results.push((
            "waist_after_system",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = mode_overlap();
        results.push((
            "mode_overlap",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = mode_matching_distances();
        results.push((
            "mode_matching_distances",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = g_parameter();
        results.push((
            "g_parameter",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = cavity_waist();
        results.push((
            "cavity_waist",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = mirror_spot_radii();
        results.push((
            "mirror_spot_radii",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = gouy_phase_one_pass();
        results.push((
            "gouy_phase_one_pass",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = round_trip_stability();
        results.push((
            "round_trip_stability",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = round_trip_q();
        results.push((
            "round_trip_q",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = round_trip_gouy();
        results.push((
            "round_trip_gouy",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = thick_lens_matrix();
        results.push((
            "thick_lens_matrix",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = thick_lens_focal_length();
        results.push((
            "thick_lens_focal_length",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = thin_lens_image();
        results.push((
            "thin_lens_image",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = abbe_number();
        results.push((
            "abbe_number",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = partial_dispersion();
        results.push((
            "partial_dispersion",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = axial_colour();
        results.push((
            "axial_colour",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = achromat_powers();
        results.push((
            "achromat_powers",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = secondary_spectrum();
        results.push((
            "secondary_spectrum",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = cardinal_points();
        results.push((
            "cardinal_points",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = system_image();
        results.push((
            "system_image",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = matrix_from_cardinal();
        results.push((
            "matrix_from_cardinal",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = surface_seidel();
        results.push((
            "surface_seidel",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = system_seidel();
        results.push((
            "system_seidel",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = stop_shift_seidel();
        results.push((
            "stop_shift_seidel",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = thin_lens_seidel();
        results.push((
            "thin_lens_seidel",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        OUT.with(|out| out.borrow_mut().clear());
        let result = best_form_shape();
        results.push((
            "best_form_shape",
            result.map(|()| OUT.with(|out| out.borrow().join("\n"))),
        ));
        results
    }
}

/// Given the README examples, when each tested copy runs, then its printed lines equal the block after the example.
#[test]
fn readme_examples_run_and_print_the_shown_result() {
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let trimmed = |text: &str| -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let mut blocks = readme.split("```rust\n").skip(1);
    let results = readme_copies::run_all();
    assert_eq!(results.len(), 51);
    for (name, result) in results {
        let block = blocks.next().expect("a README block for each copy");
        let (code, rest) = block.split_once("```").unwrap();
        let shown = rest
            .split_once("```text\n")
            .expect("a printed result after the example")
            .1;
        let shown = shown.split("```").next().unwrap();
        let printed = result.unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(shown.trim_end(), printed, "{name}: printed result");
        let mut readme_lines = trimmed(code);
        if readme_lines.iter().any(|line| line.starts_with("fn main")) {
            readme_lines.retain(|line| !line.starts_with("fn main") && line != "Ok(())");
            readme_lines.pop();
        }
        let from = source
            .split_once(&format!("pub(super) fn {name}("))
            .unwrap()
            .1;
        let body = from
            .split_once("// begin\n")
            .unwrap()
            .1
            .split_once("// end")
            .unwrap()
            .0;
        assert_eq!(readme_lines, trimmed(body), "{name}: example text");
    }
    assert!(blocks.next().is_none(), "a README block has no tested copy");
}

#[test]
fn readme_dump() {
    let mut text = String::new();
    for (name, result) in readme_copies::run_all() {
        match result {
            Ok(printed) => text.push_str(&format!("=== {name}\n{printed}\n")),
            Err(error) => text.push_str(&format!("=== {name}\nERROR {error}\n")),
        }
    }
    std::fs::write(
        concat!(env!("CARGO_MANIFEST_DIR"), "/target/gen/outputs.txt"),
        text,
    )
    .unwrap();
}
// GENERATED-README-EXAMPLES-END
