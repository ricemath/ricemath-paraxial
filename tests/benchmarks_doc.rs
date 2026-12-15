//! The measured table in docs/benchmarks.md keeps its format.

#[cfg(test)]
mod common;

const DOC: &str = include_str!("../docs/benchmarks.md");

/// Given docs/benchmarks.md, when read, then each batch function has three measurements for 64, 1000 and 100000 elements, and the command is there.
#[test]
fn table_has_three_measurements_per_function_and_size() {
    assert!(DOC.contains("| function | n | scalar loop | scalar kernel | SIMD kernel |"));
    let mut rows = std::collections::BTreeSet::new();
    for line in DOC.lines().filter(|l| l.starts_with("| ")) {
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 5, "row {line:?}");
        if cells[0] == "function" || cells[0] == "---" {
            continue;
        }
        assert!(["rayleigh_range", "divergence_half_angle"].contains(&cells[0]));
        assert!(["64", "1000", "100000"].contains(&cells[1]));
        for v in &cells[2..] {
            assert!(
                v.parse::<f64>().is_ok_and(|x| x.is_finite() && x > 0.0),
                "value {v:?}"
            );
        }
        assert!(rows.insert((cells[0], cells[1])), "duplicate row {line:?}");
    }
    assert_eq!(rows.len(), 6);
    assert!(DOC.contains("cargo bench --offline --locked -j 2 --bench batch\n"));
    assert!(DOC.contains("cargo bench --offline --locked -j 2 --bench batch --features simd"));
}

/// Given README.md, when read, then it shows the feature and says results have the same bits.
#[test]
fn readme_shows_feature_and_same_bits() {
    let readme = include_str!("../README.md");
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
}
