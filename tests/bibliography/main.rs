//! Given a small sample tree, `tools/bibliography.py --check` fails with the name of the fault.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "/// Alpha.\npub fn alpha() {}\n\n/// Beta.\npub fn beta() {}\n";
const WORKS: &str = "[w1]\nkind = \"book\"\nauthors = [\"Author, A.\"]\ntitle = \"A book\"\n\
year = 2000\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/demo.md#alpha\"\n\n\
[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/demo.md#beta\"\n\
refs = [{work = \"w1\", locator = \"missing\", read = \"none\", role = \"formula\"}]\n";
const METHODS: &str = "# Methods\n\n## alpha\n\n**Definition.** Alpha is a definition.\n\n\
## beta\n\nBeta comes from a book that nobody read.\n";

struct Sample {
    dir: PathBuf,
}

impl Sample {
    /// Builds a passing sample: alpha is complete, beta is a listed gap.
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("bib_test_{name}_{}", std::process::id()));
        drop(fs::remove_dir_all(&dir));
        let sample = Self { dir };
        sample.put("src/demo.rs", SRC);
        sample.put("docs/bibliography/works.toml", WORKS);
        sample.put("docs/bibliography/functions.toml", FUNCS);
        sample.put("docs/bibliography/first-gaps.txt", "beta\n");
        sample.put("docs/missing-citations.txt", "beta\tno source was read\n");
        sample.put("docs/methods/demo.md", METHODS);
        let (code, text) = sample.run("--write");
        assert_eq!(code, 0, "write failed: {text}");
        sample
    }

    fn put(&self, rel: &str, text: &str) {
        let path = self.dir.join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(path, text).expect("write");
    }

    fn get(&self, rel: &str) -> String {
        fs::read_to_string(self.dir.join(rel)).expect("read")
    }

    fn run(&self, mode: &str) -> (i32, String) {
        let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
        let out = Command::new("python3")
            .arg("-I")
            .arg(tool)
            .arg(mode)
            .arg("--root")
            .arg(&self.dir)
            .output()
            .expect("python3");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// Runs `--check` and demands a failure that mentions every needle.
    fn fails_with(&self, needles: &[&str]) {
        let (code, text) = self.run("--check");
        assert_eq!(code, 1, "the check passed, but it must fail: {text}");
        for needle in needles {
            assert!(text.contains(needle), "{needle:?} not in: {text}");
        }
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.dir));
    }
}

fn python_present() -> bool {
    Command::new("python3").arg("--version").output().is_ok()
}

#[test]
fn sample_passes() {
    if !python_present() {
        return;
    }
    let s = Sample::new("passes");
    assert_eq!(s.run("--check"), (0, String::new()));
    // The written rustdoc names the method and the read state.
    let src = s.get("src/demo.rs");
    assert!(src.contains("/// # References"), "{src}");
    assert!(src.contains("not read"), "{src}");
    assert!(s.get("docs/bibliography/works.bib").contains("@book{w1,"));
}

#[test]
fn new_public_function_without_entry_fails() {
    if !python_present() {
        return;
    }
    let s = Sample::new("noentry");
    s.put(
        "src/demo.rs",
        &format!("{SRC}\n/// Gamma.\npub fn gamma() {{}}\n"),
    );
    s.fails_with(&["gamma: no entry"]);
}

#[test]
fn read_none_function_must_be_in_gap_list() {
    if !python_present() {
        return;
    }
    let s = Sample::new("gaplist");
    s.put("docs/missing-citations.txt", "");
    s.fails_with(&["beta: not complete"]);
    // A gap name that first-gaps.txt does not hold fails too.
    s.put("docs/missing-citations.txt", "beta\tr\n");
    s.put("docs/bibliography/first-gaps.txt", "");
    s.fails_with(&["beta: gap name is not in docs/bibliography/first-gaps.txt"]);
}

#[test]
fn complete_function_in_gap_list_fails() {
    if !python_present() {
        return;
    }
    let s = Sample::new("complete");
    s.put("docs/missing-citations.txt", "alpha\tr\nbeta\tr\n");
    s.put("docs/bibliography/first-gaps.txt", "alpha\nbeta\n");
    s.fails_with(&["alpha: complete, but listed"]);
}

#[test]
fn gap_name_not_in_src_fails() {
    if !python_present() {
        return;
    }
    let s = Sample::new("nosrc");
    s.put("docs/missing-citations.txt", "beta\tr\nzeta\tr\n");
    s.put("docs/bibliography/first-gaps.txt", "beta\nzeta\n");
    s.fails_with(&["zeta: gap name does not exist in src/"]);
}

#[test]
fn entry_with_unknown_name_fails() {
    if !python_present() {
        return;
    }
    let s = Sample::new("unknown");
    let extra = "\n[\"nothing\"]\nkind = \"same-as\"\nof = \"alpha\"\n";
    s.put(
        "docs/bibliography/functions.toml",
        &format!("{FUNCS}{extra}"),
    );
    s.fails_with(&["nothing: name does not exist in src/"]);
}

#[test]
fn ref_to_unknown_work_fails() {
    if !python_present() {
        return;
    }
    let s = Sample::new("nowork");
    s.put(
        "docs/bibliography/functions.toml",
        &FUNCS.replace("w1", "w2"),
    );
    s.fails_with(&["beta: ref names no work: w2"]);
}

#[test]
fn via_and_locator_faults_fail() {
    if !python_present() {
        return;
    }
    let s = Sample::new("via");
    let via = FUNCS.replace("read = \"none\"", "read = \"via\"");
    s.put("docs/bibliography/functions.toml", &via);
    s.fails_with(&[
        "beta: read via needs `via`",
        "beta: a direct or via ref needs a locator",
    ]);
    let direct = FUNCS.replace("read = \"none\"", "read = \"direct\"");
    s.put("docs/bibliography/functions.toml", &direct);
    s.fails_with(&["beta: a direct or via ref needs a locator"]);
}

#[test]
fn missing_heading_fails() {
    if !python_present() {
        return;
    }
    let s = Sample::new("heading");
    s.put(
        "docs/methods/demo.md",
        "# Methods\n\n## alpha\n\n**Definition.** Alpha.\n",
    );
    s.fails_with(&["beta: method heading is missing"]);
}

#[test]
fn read_direct_with_locator_makes_a_function_complete() {
    if !python_present() {
        return;
    }
    let s = Sample::new("direct");
    let direct = FUNCS
        .replace("read = \"none\"", "read = \"direct\"")
        .replace("locator = \"missing\"", "locator = \"eq. 3\"");
    s.put("docs/bibliography/functions.toml", &direct);
    // Now beta is complete, so it must leave the gap list.
    s.fails_with(&["beta: complete, but listed"]);
    s.put("docs/missing-citations.txt", "");
    s.put("docs/bibliography/first-gaps.txt", "");
    let (code, text) = s.run("--write");
    assert_eq!(code, 0, "{text}");
    assert_eq!(s.run("--check"), (0, String::new()));
}

#[test]
fn made_file_is_written_by_check_not_compared() {
    if !python_present() {
        return;
    }
    let s = Sample::new("differs");
    s.put("docs/pages/bibliography.md", "edited by hand\n");
    assert_eq!(s.run("--check"), (0, String::new()));
    assert!(
        s.get("docs/pages/bibliography.md")
            .starts_with("# Bibliography")
    );
}

#[test]
fn source_file_that_differs_fails() {
    if !python_present() {
        return;
    }
    let s = Sample::new("srcdiffers");
    s.put("src/demo.rs", "/// Alpha.\n///\n/// # References\n///\n/// by hand\npub fn alpha() {}\n\n/// Beta.\npub fn beta() {}\n");
    s.fails_with(&["src/demo.rs: differs from what --write gives"]);
}
