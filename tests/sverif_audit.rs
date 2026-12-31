//! Regression checks for the independent X audit's generator loading.
//! The packaged crate omits tools, so this repository check runs only with tools present.

#[cfg(test)]
mod common;

use std::process::Command;

#[test]
fn missing_generator_spec_or_loader_has_an_explicit_error() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        assert_ne!(std::env::var("RICEMATH_REPO_TESTS").as_deref(), Ok("1"));
        println!("tools/ is not in this package: the X audit loader check is skipped");
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import importlib.machinery
import runpy
from unittest.mock import patch

audit = runpy.run_path('tools/sverif/audit_x.py')
for spec in (None, importlib.machinery.ModuleSpec('sverif_x_generator', None)):
    with patch('importlib.util.spec_from_file_location', return_value=spec):
        try:
            audit['load_generator']()
        except ImportError as error:
            assert 'cannot load oracle generator' in str(error), str(error)
        else:
            raise AssertionError('missing spec or loader was accepted')
",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs the standard-library audit regression");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
