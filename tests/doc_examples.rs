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
