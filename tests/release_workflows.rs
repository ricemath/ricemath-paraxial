//! Release workflows are self-consistent: defined `$LIB_` names, installed tools, Java setup,
//! and the CPAN tag check. The crate package has no `.github/` folder; then the tests pass with a message.

use std::path::{Path, PathBuf};
use std::process::Command;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("skipped: .github/workflows is not in this package");
        return None;
    }
    let mut out = Vec::new();
    for e in std::fs::read_dir(&dir).expect("read workflows folder") {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "yml") {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, std::fs::read_to_string(&p).expect("read workflow")));
        }
    }
    assert!(!out.is_empty(), "no workflow file in .github/workflows");
    out.sort();
    Some(out)
}

/// Split a workflow into jobs: (job name, text). Jobs start at a two-space key under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut res: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            res.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = res.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    res
}

fn lib_names(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut v = Vec::new();
    let mut i = 0;
    while i + 4 <= b.len() {
        if &b[i..i + 4] == b"LIB_"
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            let mut j = i + 4;
            while j < b.len()
                && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit() || b[j] == b'_')
            {
                j += 1;
            }
            v.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    v
}

/// Names used but not defined: a definition is `NAME:` or `NAME=` (env block or `GITHUB_ENV`).
fn undefined_libs(text: &str) -> Vec<String> {
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !text.contains(&format!("{n}:")) && !text.contains(&format!("{n}=")))
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

#[test]
fn every_lib_name_is_defined() {
    let Some(ws) = workflows() else { return };
    for (name, text) in ws {
        let bad = undefined_libs(&text);
        assert!(bad.is_empty(), "{name}: undefined names: {bad:?}");
    }
}

#[test]
fn undefined_lib_name_is_reported() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_libs(text), vec!["LIB_B".to_string()]);
}

#[test]
fn tools_are_installed_in_the_job() {
    let Some(ws) = workflows() else { return };
    for (name, text) in ws {
        for (job, body) in jobs(&text) {
            if body.contains("cpanm ") && !body.contains("cpanm --notest") {
                continue;
            }
            if let Some(pos) = body.find("run: cpanm") {
                let before = &body[..pos];
                assert!(
                    before.contains("apt-get install -y cpanminus"),
                    "{name}/{job}: cpanm is not installed before use"
                );
                assert!(
                    before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{name}/{job}: PERL5LIB is not set in GITHUB_ENV"
                );
            }
            if let Some(pos) = body.find("-m pytest") {
                assert!(
                    body[..pos].contains("pip install") && body[..pos].contains("pytest"),
                    "{name}/{job}: pytest is not installed before use"
                );
            }
            let uses_java = body.contains("mvn ")
                || body.contains("java/check.sh")
                || body.contains("javac")
                || body.contains("java ");
            if uses_java {
                let first = ["mvn ", "java/check.sh", "javac", "java "]
                    .iter()
                    .filter_map(|k| body.find(k))
                    .min()
                    .unwrap();
                assert!(
                    body[..first].contains("actions/setup-java@"),
                    "{name}/{job}: no setup-java step before the first Java use"
                );
                assert!(
                    !body.contains("JAVA_HOME_25"),
                    "{name}/{job}: runner JDK name used"
                );
            }
        }
    }
}

/// The `run:` text of the step named `Check the tag version against the tarball`.
fn tag_step_script(text: &str) -> String {
    let start = text.find("- name: Check the tag").expect("step");
    let rest = &text[start..];
    let r = rest.find("run: |\n").expect("run block") + "run: |\n".len();
    let mut out = String::new();
    for line in rest[r..].lines() {
        if let Some(l) = line.strip_prefix("          ") {
            out.push_str(l);
            out.push('\n');
        } else if line.trim().is_empty() {
            out.push('\n');
        } else {
            break;
        }
    }
    out
}

fn run_tag_step(script: &str, tag: &str) -> bool {
    let base = std::env::temp_dir().join(format!("cpan-tag-{}-{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("dist")).unwrap();
    std::fs::write(base.join("dist/Math-RiceMath-Paraxial-0.2.0.tar.gz"), b"").unwrap();
    let envf = base.join("env");
    std::fs::write(&envf, b"").unwrap();
    let ok = Command::new("bash")
        .arg("-c")
        .arg(script)
        .env("TAG", tag)
        .env("GITHUB_ENV", &envf)
        .current_dir(&base)
        .status()
        .is_ok_and(|s| s.success());
    let _ = std::fs::remove_dir_all(&base);
    ok
}

#[test]
fn cpan_tag_check_passes_and_fails() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/cpan.yml");
    if !path.parent().unwrap().is_dir() {
        eprintln!("skipped: .github/workflows is not in this package");
        return;
    }
    if Command::new("bash").arg("--version").output().is_err() {
        eprintln!("skipped: bash is not installed");
        return;
    }
    let text = std::fs::read_to_string(&path).expect("read cpan.yml");
    let script = tag_step_script(&text);
    assert!(run_tag_step(&script, "v0.2.0"), "v0.2.0 must pass");
    assert!(
        run_tag_step(&script, "perl-v0.2.0"),
        "perl-v0.2.0 must pass"
    );
    assert!(!run_tag_step(&script, "v0.2.1"), "v0.2.1 must fail");
}
