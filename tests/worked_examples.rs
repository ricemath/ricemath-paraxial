//! Worked examples of docs/pages/examples.md: each Rust block gives its report, and the page shows it.

use std::path::Path;

use ricemath_paraxial::Error;

/// Given a 0.1 m lens and an object 0.3 m away, when the image is found, then it lies 0.15 m behind the lens.
fn worked_examples_block_1() -> Result<String, Error> {
    use ricemath_paraxial::thin_lens_image;
    let image = thin_lens_image(0.1_f64, 0.3)?; // focal length m, object distance m
    let report = format!(
        "image distance = {:.3} m\nmagnification = {:.3}",
        image.distance, image.magnification
    );
    Ok(report)
}

/// Given a 0.5 mm waist of 532 nm light, when the spot is checked 1 m away, then its radius is about 0.6 mm.
fn worked_examples_block_2() -> Result<String, Error> {
    use ricemath_paraxial::{beam_radius, rayleigh_range};
    let (w0, wavelength, z) = (0.0005_f64, 532e-9, 1.0); // waist radius m, vacuum wavelength m, distance m
    let zr = rayleigh_range(w0, wavelength, 1.0)?; // refractive index 1 (air)
    let w = beam_radius(w0, zr, z)?;
    let report = format!(
        "Rayleigh range = {:.3} m\nspot radius at 1 m = {:.3} mm",
        zr,
        w * 1000.0
    );
    Ok(report)
}

/// Given two mirrors of 2 m radius 0.2 m apart, when the cavity is checked, then g1 and g2 are 0.9 and it is stable.
fn worked_examples_block_3() -> Result<String, Error> {
    use ricemath_paraxial::g_parameter;
    let (length, curvature) = (0.2_f64, 0.5); // m, 1/m (radius 2 m)
    let g1 = g_parameter(length, curvature)?;
    let g2 = g_parameter(length, curvature)?;
    let product = g1 * g2;
    let report = format!(
        "g1 = {g1:.3}, g2 = {g2:.3}\ng1 * g2 = {product:.3}, stable = {}",
        (0.0..=1.0).contains(&product)
    );
    Ok(report)
}

/// Given a 0.2 m lens and a 1 mm ray, when it crosses 0.1 m of air, then its height is 0.5 mm.
fn worked_examples_block_4() -> Result<String, Error> {
    use ricemath_paraxial::{Ray, propagation, system_matrix, thin_lens, trace_ray};
    let focal_length = 0.2_f64; // m
    let system = system_matrix(&[thin_lens(focal_length)?, propagation(0.1)?])?;
    let out = trace_ray(system, Ray::new(0.001, 0.0))?; // height m, slope rad
    let report = format!(
        "height = {:.4} mm\nslope = {:.4} rad",
        out.height * 1000.0,
        out.slope
    );
    Ok(report)
}

/// Given the examples page, when each Rust block is compared with its test body, then the two are equal.
#[test]
fn worked_examples_blocks_match_their_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").exists() {
        println!("docs/pages is not in this crate: the examples check is skipped");
        return;
    }
    let page = std::fs::read_to_string(root.join("docs/pages/examples.md")).unwrap();
    let source = include_str!("worked_examples.rs");
    let trimmed = |text: &str| text.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let blocks: Vec<&str> = page.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 4);
    for (index, block) in blocks.iter().enumerate() {
        let name = format!("fn worked_examples_block_{}()", index + 1);
        let body = source.split_once(&name).unwrap().1;
        let body = body.split_once('{').unwrap().1.split("\n}").next().unwrap();
        let block = block.split("```").next().unwrap();
        assert_eq!(trimmed(block.trim()), trimmed(body).trim(), "{name}");
    }
}

/// Given the examples page, when each Rust block runs, then its report equals the printed result below it.
#[test]
fn worked_examples_reports_match_the_page() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").exists() {
        println!("docs/pages is not in this crate: the examples check is skipped");
        return Ok(());
    }
    let page = std::fs::read_to_string(root.join("docs/pages/examples.md")).unwrap();
    let results: Vec<&str> = page
        .split("```text\n")
        .skip(1)
        .map(|block| block.split("```").next().unwrap().trim_end())
        .collect();
    let reports = [
        worked_examples_block_1()?,
        worked_examples_block_2()?,
        worked_examples_block_3()?,
        worked_examples_block_4()?,
    ];
    assert_eq!(results.len(), reports.len());
    for (index, report) in reports.iter().enumerate() {
        assert_eq!(report.trim_end(), results[index], "example {}", index + 1);
    }
    Ok(())
}
