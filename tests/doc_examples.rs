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
        "## What you can compute",
        "## Install and trace a ray",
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
    let metadata = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/metadata.toml"
    ))
    .unwrap();
    assert!(string_value(&metadata, "description").len() <= 350);
    let topics = list_values(&metadata, "topics");
    assert!((1..=20).contains(&topics.len()));
    for topic in topics {
        assert!(topic.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'));
    }
    assert!((10..=20).contains(&list_values(&metadata, "search_phrases").len()));
}
