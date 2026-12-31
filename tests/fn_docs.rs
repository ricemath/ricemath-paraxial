//! Given Rust source, the documentation lint reports missing sections and ignores examples.

#[cfg(test)]
mod common;
#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

use std::process::Command;

#[cfg(unix)]
#[test]
fn public_function_docs_require_sections() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given source snippets; when checked, then each diagnostic names only missing sections.
    let program = r####"
import runpy
check = runpy.run_path('tools/lint/check_fn_docs.py')['check_source']
docs = '/// # Usage\n/// # Examples\n/// # See also\n'
assert check('pub fn sample_ratio() {}', 'src/generated/sample.rs') == []
assert check('pub fn sample_f32() {}', 'src/generated/sample.rs') == []
assert check('pub fn sample_ratio() {}', 'src/sample.rs')
assert check('pub fn sample_f32() {}', 'src/sample.rs')
assert check(docs + 'pub fn ok() {}', 'sample.rs') == []
assert check('pub fn missing() {}', 'sample.rs') == [
    'sample.rs:1: missing: missing # Usage, # Examples, # See also']
assert check(docs + 'pub fn fallible() -> Result<(), Error> {}', 'sample.rs') == [
    'sample.rs:4: fallible: missing # Errors']
assert check(docs + '/// # Errors\n#[must_use]\npub\nconst fn new() ->\ncore::result::Result<(), Error> {}', 'sample.rs') == []
assert check('pub(crate) fn internal() {}\nfn private() {}', 'sample.rs') == []
assert check('// pub fn fake() {}\n/* nested /* pub fn fake() {} */ */\n'
             'const TEXT: &str = r###"pub fn fake() {}"###;', 'sample.rs') == []
assert check('/// ```\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\n'
             'pub fn missing() {}', 'sample.rs') == [
    'sample.rs:6: missing: missing # Usage, # Examples, # See also']
assert check(docs + 'pub async fn ok() {}\npub fn missing() {}', 'sample.rs') == [
    'sample.rs:5: missing: missing # Usage, # Examples, # See also']
"####;
    let output = Command::new("python3")
        .args(["-I", "-c", program])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run documentation lint checks");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(unix)]
#[test]
fn crate_public_function_docs_pass() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the crate; when the CLI runs, then all public functions have the required sections.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run documentation lint");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
