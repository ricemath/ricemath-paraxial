//! Tests of tools/lint.sh in a temporary git repository with a false linter on its own small PATH.
//! The crate file has no tools/ folder: then the test prints a message and passes.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn find_tool(name: &str) -> PathBuf {
    let path = std::env::var_os("PATH").expect("PATH is set");
    std::env::split_paths(&path)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
        .unwrap_or_else(|| panic!("tool {name} not found"))
}

struct Fixture {
    root: PathBuf,
    bin: PathBuf,
}

fn run(dir: &Path, bin: &Path, program: &str, args: &[&str], status: &str) -> Output {
    Command::new(find_tool(program))
        .args(args)
        .current_dir(dir)
        .env("PATH", bin)
        .env("HOME", dir)
        .env("FAKE_STATUS", status)
        .output()
        .expect("program runs")
}

fn make_fixture(script: &Path, tag: &str) -> Fixture {
    let root = std::env::temp_dir().join(format!("lint-script-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let bin = root.join("fakebin");
    fs::create_dir_all(&bin).unwrap();
    for tool in [
        "git", "grep", "sort", "cut", "mktemp", "rm", "touch", "cat", "printf", "dirname", "tee",
        "sed",
    ] {
        std::os::unix::fs::symlink(find_tool(tool), bin.join(tool)).unwrap();
    }
    // The false linter: it answers with the status in FAKE_STATUS, one program for each tool of the two languages.
    let fake = bin.join("fake");
    fs::write(&fake, "#!/bin/sh\nexit \"${FAKE_STATUS:-0}\"\n").unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    for tool in ["cc", "c++", "gfortran"] {
        std::os::unix::fs::symlink(&fake, bin.join(tool)).unwrap();
    }
    let sh = root.join("tools");
    fs::create_dir_all(&sh).unwrap();
    fs::copy(script, sh.join("lint.sh")).unwrap();
    for dir in ["capi/include", "fortran/src"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(root.join("capi/a.c"), "int a;\n").unwrap();
    fs::write(root.join("fortran/src/a.f90"), "end\n").unwrap();
    let git = |args: &[&str]| {
        let out = run(&root, &bin, "git", args, "0");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.invalid",
        "commit",
        "-q",
        "-m",
        "base",
    ]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Fixture { root, bin }
}

fn lint(f: &Fixture, args: &[&str], status: &str) -> (i32, String) {
    let mut all = vec!["tools/lint.sh"];
    all.extend_from_slice(args);
    let out = run(&f.root, &f.bin, "sh", &all, status);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}

fn script() -> Option<PathBuf> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint.sh");
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir() {
        println!("no tools/ folder here (crate file): lint script test skipped");
        return None;
    }
    assert!(script.is_file(), "tools/lint.sh is absent");
    Some(script)
}

#[test]
fn clean_branch_names_no_language() {
    let Some(s) = script() else { return };
    let f = make_fixture(&s, "clean");
    let (code, text) = lint(&f, &[], "0");
    assert_eq!(code, 0, "{text}");
    assert!(
        !text.contains("lint: capi") && !text.contains("lint: fortran"),
        "{text}"
    );
}

#[test]
fn new_untracked_file_lints_only_its_language() {
    let Some(s) = script() else { return };
    let f = make_fixture(&s, "one");
    fs::write(f.root.join("fortran/src/new.f90"), "end\n").unwrap();
    let (code, text) = lint(&f, &[], "0");
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("lint: fortran is done"), "{text}");
    assert!(!text.contains("lint: capi"), "{text}");
}

#[test]
fn finding_exits_1_and_names_the_language() {
    let Some(s) = script() else { return };
    let f = make_fixture(&s, "red");
    let (code, text) = lint(&f, &["capi"], "1");
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: capi has findings"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some(s) = script() else { return };
    let f = make_fixture(&s, "missing");
    fs::remove_file(f.bin.join("gfortran")).unwrap();
    let (code, text) = lint(&f, &["fortran"], "0");
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: fortran has findings"), "{text}");
}
