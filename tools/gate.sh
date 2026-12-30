#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# $HOME/.local/rlang/bin is last: its cc, gcc and make must not hide the system tools.
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint dotnet java javac javadoc \
  aarch64-linux-gnu-gcc cobc mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove \
  python3 pyright qemu-aarch64 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
Rscript --vanilla -e 'quit(status = if (requireNamespace("testthat", quietly = TRUE)) 0L else 1L)' \
  || fail "required R package testthat is missing"
# maturin: the program on PATH (pipx, cargo install, pip) or else the Python module.
command -v maturin >/dev/null 2>&1 || python3 -c 'import maturin' >/dev/null 2>&1 \
  || fail "required Python module maturin is missing (no maturin program on PATH either)"
run_maturin() { command -v maturin >/dev/null 2>&1 && { maturin "$@"; return; }; python3 -m maturin "$@"; }
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "vendored ricemath-core copy matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "NOTICE: the licence texts of the compiled crates are current (third_party_notices --check)"
python3 -I tools/third_party_notices.py --check
python3 -I - <<'PY_NOTICE'
import pathlib
import sys

errors = []
for path, text in (("wasm/build-npm.sh", None), ("wasm/js/package.json", None),
                   (".github/workflows/c-release.yml", None)):
    if "NOTICE" not in pathlib.Path(path).read_text(encoding="utf-8"):
        errors.append(path + " does not carry NOTICE")
if pathlib.Path("go/NOTICE").read_bytes() != pathlib.Path("NOTICE").read_bytes():
    errors.append("go/NOTICE differs from the root NOTICE")
for error in errors:
    print("gate: ERROR: " + error, file=sys.stderr)
sys.exit(1 if errors else 0)
PY_NOTICE

step "workflow actions are pinned by full commit hash"
# An absent workflow directory or an empty glob needs no action pins.
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  number=0
  while IFS= read -r line || [ -n "$line" ]; do
    number=$((number + 1))
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses: ]]; then
      pin='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40} # [^[:space:]]+([[:space:]].*)?$'
      [[ "$line" =~ $pin ]] || fail "$workflow:$number: workflow actions must use a full commit hash and # TAG"
    fi
  done < "$workflow"
done

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "npm workflow: a tag publishes from environment npm, a manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "user text: no plan row, no task name, no Row/task before a task name in pages, README, spec citations, src doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "std float methods: no inexact std method on a float value in src/ (standard-library check)"
python3 -I tools/check_std_float.py --self-test
python3 -I tools/check_std_float.py src

step "retired macOS runners (macos-13, macos-14) are not named in workflows"
# GitHub retired these runners; a workflow that names them never gets a runner.
retired=$(grep -n -E 'macos-1[34]' .github/workflows/*.yml 2>/dev/null || true)
if [ -n "$retired" ]; then fail "retired macOS runner named (use macos-15-intel or macos-15): $retired"; fi

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "PyPI publish job: triggers, needs, environment, id-token, version check"
python3 -I - .github/workflows/wheels.yml <<'PY_PUBLISH'
import re
import sys

path = sys.argv[1]
text = open(path, encoding="utf-8").read()
errors = []

# Triggers: the py-v* tag only, and no v* tag (the Rust tag must not start the workflow).
trigger = re.search(r"^on:\n(.*?)^permissions:", text, re.M | re.S)
if not trigger:
    errors.append("no on: block")
else:
    tags = re.findall(r'tags:\s*\[(.*?)\]', trigger.group(1))
    if tags != ['"py-v*"']:
        errors.append("tag trigger must be exactly py-v*, found %s" % tags)
    if "workflow_dispatch" not in trigger.group(1):
        errors.append("workflow_dispatch trigger is missing")

# Split the jobs: each job starts with a two-space key under jobs:.
jobs_text = text.split("\njobs:\n", 1)[1] if "\njobs:\n" in text else ""
parts = re.split(r"^  ([A-Za-z0-9_-]+):\n", jobs_text, flags=re.M)
jobs = {parts[i]: parts[i + 1] for i in range(1, len(parts), 2)}
if "publish" not in jobs:
    errors.append("no job publish")
else:
    publish = jobs["publish"]
    build = [name for name in jobs if name != "publish"]
    if not build:
        errors.append("no build job before publish")
    needs = re.search(r"^    needs:\s*(.*)$", publish, re.M)
    needed = [n.strip() for n in needs.group(1).strip("[]").split(",")] if needs else []
    if not needed or not set(needed) <= set(build):
        errors.append("publish must need the build jobs, found needs %r" % needed)
    if not re.search(r"^    if:\s*startsWith\(github\.ref, 'refs/tags/py-v'\)", publish, re.M):
        errors.append("publish must run only on refs/tags/py-v")
    if not re.search(r"^      name: pypi$", publish, re.M):
        errors.append("publish environment must be pypi")
    if "url: https://pypi.org/p/pyrmathparaxial" not in publish:
        errors.append("publish environment url must be https://pypi.org/p/pyrmathparaxial")
    if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
        errors.append("publish must use pypa/gh-action-pypi-publish with packages-dir: dist")
    if 'expected="${TAG#py-v}"' not in publish or "python/pyproject.toml" not in publish:
        errors.append("publish must check the version of python/pyproject.toml against the tag")
    for name, body in jobs.items():
        has_id_token = re.search(r"id-token:\s*write", body) is not None
        if has_id_token != (name == "publish"):
            errors.append("id-token: write must be only in publish (job %s)" % name)

for error in errors:
    print("gate: ERROR: " + path + ": " + error, file=sys.stderr)
sys.exit(1 if errors else 0)
PY_PUBLISH

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
import sys

LICENSE = "MIT OR Apache-2.0"
errors = []


def unquote(value):
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        return value[1:-1]
    return value


with open(".zenodo.json", encoding="utf-8") as handle:
    zenodo = json.load(handle)
with open("CITATION.cff", encoding="utf-8") as handle:
    cff_lines = handle.read().splitlines()

cff = {}
for line in cff_lines:
    match = re.match(r"^([A-Za-z-]+):\s*(.*)$", line)
    if match:
        cff[match.group(1)] = unquote(match.group(2))
    owner = re.match(r"^\s*(?:-\s+)?(orcid|doi|date-released):\s*(.*)$", line)
    if owner and unquote(owner.group(2)) != "":
        errors.append("CITATION.cff: %s must be empty" % owner.group(1))

if cff.get("cff-version") != "1.2.0":
    errors.append("CITATION.cff: cff-version must be 1.2.0")
if not cff.get("title"):
    errors.append("CITATION.cff: title is missing")
if cff.get("license") != LICENSE:
    errors.append("CITATION.cff: license must be " + LICENSE)
if zenodo.get("title") != cff.get("title"):
    errors.append(".zenodo.json: title differs from CITATION.cff")
if zenodo.get("license") != LICENSE:
    errors.append(".zenodo.json: license must be " + LICENSE)
for key in ("doi", "publication_date"):
    if zenodo.get(key, "") != "":
        errors.append(".zenodo.json: %s must be empty" % key)
for creator in zenodo.get("creators", []):
    if creator.get("orcid", "") != "":
        errors.append(".zenodo.json: creator orcid must be empty")
for error in errors:
    print("gate: ERROR: " + error, file=sys.stderr)
sys.exit(1 if errors else 0)
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import sys
import tarfile
import tempfile

LIMIT = 5000000
FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# The extra include paths of Cargo.toml that a test of the crate reads (none); a path that ends
# in "/" is a folder.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def die(message):
    print("gate: ERROR: crates.io package: " + message, file=sys.stderr)
    sys.exit(1)


def allowed(path):
    if path in FILES:
        return True
    return any(path == prefix or (prefix.endswith("/") and path.startswith(prefix))
               for prefix in FOLDERS + EXTRA)


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    die("cargo package --list failed (exit %d): %s" % (run.returncode, run.stderr.strip()))
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        die("path not allowed in the package: " + path)
for path in REQUIRED:
    if path not in paths:
        die("required path missing from the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    die("archive is %d bytes, more than %d" % (size, LIMIT))
print("crates.io package: %d files, archive %d bytes" % (len(paths), size))
PY

step "crates.io package: the unpacked package passes its own tests (no python3, node or git)"
python3 -I - <<'PY'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

root = os.getcwd()
run = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    if "failed to select a version for the requirement `ricemath-core" in run.stderr:
        # Cargo resolves the package against the registry, not against [patch.crates-io]. Until
        # ricemath-core 0.1.3 is published this step cannot build the package.
        print("gate: NOTICE: package test skipped: ricemath-core 0.1.3 is not published yet")
        sys.exit(0)
    sys.exit("gate: ERROR: cargo package failed: " + run.stderr.strip())
crates = glob.glob(os.path.join(root, "target", "package", "ricemath-paraxial-*.crate"))
if len(crates) != 1:
    sys.exit("gate: ERROR: expected exactly one .crate file, found %d" % len(crates))
work = tempfile.mkdtemp(prefix="package-test-", dir=tempfile.gettempdir())
try:
    unpacked = os.path.join(work, "unpacked")
    os.mkdir(unpacked)
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(unpacked)
    folders = glob.glob(os.path.join(unpacked, "ricemath-paraxial-*"))
    if len(folders) != 1:
        sys.exit("gate: ERROR: the package has no single folder")
    # A PATH with the build tools only; python3, node and git print a message and end with 127.
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bin_dir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bin_dir, tool)
        with open(path, "w") as handle:
            handle.write("#!/bin/sh\necho '%s is not available in the package test' >&2\nexit 127\n" % tool)
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bin_dir
    env["CARGO_TARGET_DIR"] = os.path.join(root, "target", "package-test")
    test = subprocess.run(
        ["cargo", "test", "--offline"], cwd=folders[0], env=env,
        capture_output=True, text=True, check=False,
    )
    if test.returncode != 0:
        print(test.stdout)
        print(test.stderr, file=sys.stderr)
        sys.exit("gate: ERROR: the tests of the unpacked package failed")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    if total == 0:
        sys.exit("gate: ERROR: the unpacked package ran 0 tests")
    print("unpacked package: %d tests passed" % total)
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function shows its sources and its method (standard-library check)"
python3 -I tools/bibliography.py --check

step "user pages match docs/pages/functions.md (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "SIMD feature: lint, tests and scalar no_std fallback"
cargo clippy --offline --locked $J -p ricemath-paraxial --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-paraxial --features simd
cargo test --offline --locked $J -p ricemath-paraxial --no-default-features --features simd --test batch

step "SIMD feature: ARM64 NEON lint and batch tests under the emulator"
A64="aarch64-unknown-linux-gnu"
A64_CFG=(--config "target.$A64.linker=\"aarch64-linux-gnu-gcc\""
  --config "target.$A64.runner=[\"qemu-aarch64\",\"-L\",\"/usr/aarch64-linux-gnu\"]")
cargo clippy --offline --locked $J -p ricemath-paraxial --all-targets --features simd \
  --target "$A64" "${A64_CFG[@]}" -- -D warnings
cargo test --offline --locked $J -p ricemath-paraxial --features simd --target "$A64" \
  "${A64_CFG[@]}" --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-paraxial-capi
mkdir -p target/capi
step "C library: optimized fixture replay and error contracts"
cargo test --offline --locked $J --release -p ricemath-paraxial-capi --test replay
step "C library: release workflow and archive documentation"
cargo test --offline --locked $J --release -p ricemath-paraxial-capi --test c_release_workflow
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-paraxial-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_paraxial_capi.a
step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_paraxial_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual
step "C library: every example of docs/c-api.md runs and prints the shown result"
python3 -I capi/tests/check_page_examples.py docs/c-api.md target/release/libricemath_paraxial_capi.a
step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-paraxial-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_paraxial_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-paraxial-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node wasm/tests/modes.mjs target/wasm/ricemath_paraxial_wasm.wasm
node --test wasm/tests/readme.mjs
node --test wasm/tests/measured.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_paraxial_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
export STATICCHECK_CACHE="${STATICCHECK_CACHE:-$PWD/target/staticcheck}"
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for dir in fixtures data; do
  src=tests/$dir
  [ "$dir" = fixtures ] || src=tests/data
  for copy in go/testdata/$dir/*; do
    cmp -s "$copy" "$src/$(basename "$copy")" || { printf 'differs: %s and %s\n' "$src/$(basename "$copy")" "$copy"; exit 1; }
  done
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
tar -cf - go | tar -xf - -C "$tmp"
cp NOTICE "$tmp/NOTICE"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/paraxial
  go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff
)
rm -rf "$tmp"

step "Java: javac -Xlint:all -Werror, tests, javadoc -Xdoclint:all (java/)"
cargo build --offline --locked $J --release -p ricemath-paraxial-capi
mkdir -p target/java/classes target/java/test target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/classes $(find java/src/main/java -name '*.java')
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test $(find java/src/test/java -name '*.java')
java --enable-native-access=ALL-UNNAMED -Dricemath.paraxial.lib="$PWD/target/release/libricemath_paraxial_capi.so" \
  -Dricemath.root="$PWD" -cp target/java/classes:target/java/test com.ricemath.paraxial.AllTests
python3 -I tools/java/gen_uncertain.py --check
step "Java: bundled jar replay, loader cleanup, Maven metadata and workflow"
bash java/check.sh

step "C#: build, format, console tests (csharp/)"
cargo build --offline --locked $J --release -p ricemath-paraxial-capi
csharp_empty=$(mktemp -d)
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
dotnet restore csharp/tests/RiceMath.Paraxial.Tests.csproj --source "$csharp_empty"
dotnet build csharp/tests/RiceMath.Paraxial.Tests.csproj --no-restore -c Release
dotnet format csharp/tests/RiceMath.Paraxial.Tests.csproj --verify-no-changes --no-restore
RICEMATH_PARAXIAL_LIB="$PWD/target/release/libricemath_paraxial_capi.so" \
  dotnet target/csharp/bin/RiceMath.Paraxial.Tests/Release/net10.0/RiceMath.Paraxial.Tests.dll
rmdir "$csharp_empty"
python3 -I tools/csharp/gen_uncertain.py --check
step "C#: pack for this platform into target/, replay against the package only (csharp/check.sh)"
bash csharp/check.sh
step "C#: pack the NuGet package and replay the fixtures from it (csharp/pack.sh)"
bash csharp/pack.sh

step "Go: every C uncertainty form has a U and a Propagate form (coverage test)"
python3 -I tools/go_uncertain_coverage.py

step "Ada: optional toolchain and AUnit checks"
# gnatcheck lives in a folder that is not on the default PATH; use it when it exists.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
bash ada/check.sh

step "Ada: every uncertainty form of the C header has an Ada form (coverage test)"
python3 -I tools/ada_uncertain_coverage.py || fail "Ada uncertainty coverage failed"
# The feature files need pytest-bdd: pytest exit 5 means they were skipped, which is allowed here.
bdd_rc=0
python3 -m pytest -q -p no:cacheprovider tests/test_bdd_ada_uncertain_inventory.py tests/test_bdd_ada_uncertain_gate.py tests/test_bdd_ada_uncertain_docs.py || bdd_rc=$?
[ "$bdd_rc" -eq 0 ] || [ "$bdd_rc" -eq 5 ] || fail "Ada uncertainty coverage tests failed"

step "Fortran: uncertain-number generics (fortran/check.sh; it skips itself without gfortran and fpm)"
bash fortran/check.sh

step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python && ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-paraxial-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PARAXIAL_LIB="$PWD/target/release/libricemath_paraxial_capi.so" RICEMATH_PARAXIAL_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: pyo3 package build (own Cargo.lock, outside the root workspace) and its tests"
cargo build --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --all-targets -- -D warnings
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PARAXIAL_LIB="$PWD/target/release/libricemath_paraxial_capi.so" PYRMATHPARAXIAL_PYO3_LIB="$PWD/target/pyo3/debug/lib_native_pyo3.so" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
step "Python: maturin wheel (pyo3 module and ctypes layer), install and replay through pyo3"
# The ctypes layer of the wheel: the Python files and the release C library in pyrmathparaxial/_lib/.
# Both copies are ignored by git (python/.gitignore).
mkdir -p python/pyrmathparaxial/_lib
cp target/release/libricemath_paraxial_capi.so python/pyrmathparaxial/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
# The wheel name is fixed, so a new build replaces the wheel of an earlier run.
(cd python && CARGO_BUILD_JOBS=2 run_maturin build --release --offline --locked --quiet \
  --target-dir ../target/pyo3 --out ../target/pyo3-wheels)
mapfile -t WHEELS < <(find target/pyo3-wheels -maxdepth 1 -name 'pyrmathparaxial-*.whl' | sort)
[ "${#WHEELS[@]}" -eq 1 ] || fail "expected exactly one pyrmathparaxial wheel, found ${#WHEELS[@]}"
WHEEL=${WHEELS[0]}
[[ "$(basename "$WHEEL")" =~ ^pyrmathparaxial-0\.1\.2-cp311-abi3-[A-Za-z0-9_.]+\.whl$ ]] || fail "unexpected wheel name $WHEEL"
python3 -I - "$WHEEL" <<'PY_WHEEL'
import sys
import zipfile

names = zipfile.ZipFile(sys.argv[1]).namelist()
if not any(n.startswith("pyrmathparaxial/_native_pyo3.") for n in names):
  sys.exit(f"{sys.argv[1]}: no pyo3 module pyrmathparaxial/_native_pyo3")
for n in ("__init__.py", "_native.py", "_functions.py", "_errors.py", "_library.py", "__init__.pyi", "py.typed"):
  if f"pyrmathparaxial/{n}" not in names:
    sys.exit(f"{sys.argv[1]}: no ctypes layer file pyrmathparaxial/{n}")
if not any(n.startswith("pyrmathparaxial/_lib/") and "ricemath_paraxial_capi" in n for n in names):
  sys.exit(f"{sys.argv[1]}: no C library in pyrmathparaxial/_lib/")
if any(n.startswith(("pyrmathparaxial/tests", "tests/", "pyo3/")) for n in names):
  sys.exit(f"{sys.argv[1]}: holds files that are not in the package")
# The licence files of the wheel are equal to the root files (the dist-info licences folder).
archive = zipfile.ZipFile(sys.argv[1])
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
  inside = [n for n in names if n.endswith("/" + name) and ".dist-info/" in n]
  if len(inside) != 1:
    sys.exit(f"{sys.argv[1]}: expected one {name} in the dist-info, found {inside}")
  with open(name, "rb") as root:
    if archive.read(inside[0]) != root.read():
      sys.exit(f"{sys.argv[1]}: {inside[0]} differs from the root {name}")
PY_WHEEL
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --no-deps --no-index --force-reinstall --quiet "$WHEEL"
REPO=$PWD
mkdir -p target/wheel-run
(cd target/wheel-run && env -u RICEMATH_PARAXIAL_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
  "$REPO/target/wheel-venv/bin/python" - <<'PY_PYO3'
import sys

import pyrmathparaxial

backend = vars(pyrmathparaxial).get("_backend")
spec = getattr(backend, "__spec__", None)
name = getattr(spec, "name", None)
origin = str(getattr(spec, "origin", None))
if backend is None or name != "pyrmathparaxial._native_pyo3" or "wheel-venv" not in origin:
    sys.exit(f"the pyo3 module is not in use: {backend!r}, spec name {name!r}, origin {origin!r}")
print(f"import pyrmathparaxial uses {name} from {origin}")
PY_PYO3
)
(cd target/wheel-run && env -u RICEMATH_PARAXIAL_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 PYRMATHPARAXIAL_REQUIRE_PYO3=1 \
  RICEMATH_PARAXIAL_RESULTS="$REPO/target/python/fixture_results.tsv" \
  "$REPO/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . "$REPO/python/tests/test_replay.py")
step "Python: keep.rs is current (tools/gen_keep.py --check)"
python3 -I tools/gen_keep.py --check
step "Python: public typing completeness (pyright --verifytypes, 100 percent)"
PYTHONPATH=python pyright --verifytypes pyrmathparaxial --ignoreexternal
step "Python: free-threaded feature checks with the normal Python (python/pyo3)"
cargo check --offline --locked $J --no-default-features --features free-threaded --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
step "Python: source package holds no built library, installs with no C library, replays"
# maturin adds the licence files of the root crate; copies in python/ would be added twice.
rm -f python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
rm -rf target/sdist-out
(cd python && CARGO_BUILD_JOBS=2 run_maturin sdist --out ../target/sdist-out)
python3 -I - target/sdist-out <<'PY_SDIST'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("pyrmathparaxial-*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"expected one source package in {sys.argv[1]}, found {len(archives)}")
with tarfile.open(archives[0]) as archive:
    names = [m.name.split("/", 1)[1] for m in archive.getmembers() if "/" in m.name]
for bad in (".so", ".dylib", ".dll", ".a", ".lib", ".pyd"):
    found = [n for n in names if n.endswith(bad)]
    if found:
        sys.exit(f"the source package holds built files: {found[:3]}")
need = ["Cargo.toml", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "capi/Cargo.toml",
        "LICENSE-MIT", "LICENSE-APACHE", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
        "capi/src/lib.rs", "src/lib.rs"]
missing = [n for n in need if n not in names]
if missing:
    sys.exit(f"the source package lacks {missing}")
if any(n.startswith("pyrmathparaxial/_lib/") or "/_lib/" in n for n in names):
    sys.exit("the source package holds _lib/")
PY_SDIST
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
mapfile -d '' PERL_FILES < <(shopt -s globstar nullglob; printf '%s\0' perl/Makefile.PL perl/**/*.pm perl/**/*.t perl/**/*.pl | sort -z)

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
      if printf '%s\n' "$pod_output" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
    else
      printf '%s\n' "$pod_output"
      exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
python3 -I - "${PERL_FILES[@]}" <<'PY_PERL_CRITIC'
import pathlib
import re
import sys

policy = r"[A-Za-z_]\w*(?:::[A-Za-z_]\w*)+"
exception = re.compile(r"## no critic \(" + policy + r"(?:\s*,\s*" + policy + r")*\) -- \S")
for name in sys.argv[1:]:
    for number, line in enumerate(pathlib.Path(name).read_text().splitlines(), 1):
        if re.search(r"##\s*no\s+critic\b", line) and not exception.search(line):
            sys.exit(f"{name}:{number}: no critic requires a named policy and -- reason")
PY_PERL_CRITIC
perlcritic --profile perl/.perlcriticrc --severity 3 "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests and standalone CPAN tarball under prove (t/21-dist.t)"
cargo build --offline --locked $J --release -p ricemath-paraxial-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-paraxial-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_PARAXIAL_LIB="$PWD/target/release/libricemath_paraxial_capi.so" RICEMATH_PARAXIAL_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "COBOL: generated files match the C header; cobol/check.sh (cobc is required)"
require_tool cobc
python3 -I cobol/tools/gen_dispatch.py >/dev/null
python3 -I cobol/tools/gen_uncertain.py >/dev/null
git diff --exit-code --quiet -- cobol/copybooks cobol/tests/replay_dispatch.cob cobol/tests/smoke.tsv \
  cobol/tests/uncertain_dispatch.cob cobol/tests/uncertain_functions.tsv cobol/tests/uncertain_inputs.tsv docs/uncertainty-scope.md \
  || fail "cobol/tools/gen_dispatch.py output differs from the committed files"
bash cobol/check.sh

step "COBOL: every uncertainty form of the C header has a -U entry (coverage test)"
python3 -I tools/cobol_uncertain_coverage.py
python3 -m pytest -q -p no:cacheprovider tests/test_cobol_uncertain_coverage.py
# The feature file needs pytest-bdd: pytest exit 5 means it was skipped, which is allowed here.
bdd_rc=0
python3 -m pytest -q -p no:cacheprovider tests/test_bdd_cobol_uncertain_coverage.py || bdd_rc=$?
[ "$bdd_rc" -eq 0 ] || [ "$bdd_rc" -eq 5 ] || fail "tests/test_bdd_cobol_uncertain_coverage.py failed"

step "MATLAB: generated files match the C header"
MATLAB_START=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PY_MATLAB'
import pathlib
import re
import sys
for path in pathlib.Path('matlab').rglob('*.m'):
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if ('mh:ignore_style' in line and not re.search(r'mh:ignore_style\s+--\s+\S', line)
            or 'pragma Justify' in line and not re.search(r'Justify\([^,]+,[^,]+,\s*"[^"\s][^"]*"\)', line)):
            sys.exit(f'{path}:{number}: lint exception requires a reason')
PY_MATLAB
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab/
  else "$tool" --brief matlab/; fi
done
step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
MATLAB_SYSTEM=$(mkoctfile -p OCTINCLUDEDIR)
MATLAB_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
gcc -std=c99 $MATLAB_WARN -fanalyzer $MATLAB_INC -isystem "$MATLAB_SYSTEM" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_WARN $MATLAB_INC -isystem "$MATLAB_SYSTEM"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --language=c --max-configs=1 --quiet -U__cplusplus '-D__has_builtin(x)=0' $MATLAB_INC -I"$MATLAB_SYSTEM" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-paraxial-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_paraxial_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-paraxial-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_PARAXIAL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB steps: %s seconds\n' "$((SECONDS - MATLAB_START))"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_START=$SECONDS
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-paraxial-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_LIB="target/$XLL_TARGET/release/libricemath_paraxial_capi.a"
XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-paraxial-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
# Keep the XLL loadable without a separate MinGW GCC runtime DLL.
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_paraxial.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE="$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 $XLL_FLAGS -isystem "$XLL_INCLUDE"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --language=c --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-paraxial-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_paraxial.xll target/xll/fixture_results.tsv tests/fixtures
step "XLL: status decoder under wine (rare statuses)"
"$XLL_CC" $XLL_FLAGS -static-libgcc capi/tests/xll_status.c "$XLL_LIB" $NATIVE -o target/xll/xll_status.exe
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/xll_status.exe
printf 'XLL steps: %s seconds\n' "$((SECONDS - XLL_START))"

EXCEL_START=$SECONDS
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
require_tool node
require_tool tsc
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required tool typescript-eslint is missing"
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required tool @types/node is missing"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs functions-json --check
else printf 'SKIPPED: excel/tools/addin.mjs (added by the add-in build row)\n'; fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
node --input-type=module <<'JS_EXCEL'
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
const prefix = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), '.local/share/ricemath-js-tools');
const ts = createRequire(join(prefix, 'package.json'))('typescript');
const exception = /^\s*\/\/ eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*$/;
function check(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) check(path);
    else if (/\.(?:ts|js|mjs)$/.test(path)) {
      const source = readFileSync(path, 'utf8');
      const scanner = ts.createScanner(ts.ScriptTarget.Latest, false, ts.LanguageVariant.Standard, source);
      for (let token = scanner.scan(); token !== ts.SyntaxKind.EndOfFileToken; token = scanner.scan()) {
        const comment = token === ts.SyntaxKind.SingleLineCommentTrivia || token === ts.SyntaxKind.MultiLineCommentTrivia;
        const text = scanner.getTokenText();
        if (comment && text.includes('eslint-disable') && !exception.test(text)) {
          const line = source.slice(0, scanner.getTokenPos()).split('\n').length;
          throw new Error(`${path}:${line}: eslint-disable requires a named rule and -- reason`);
        }
      }
    }
  }
}
check('excel');
JS_EXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  [ -f excel/tools/addin.mjs ] || fail "required tool excel/tools/addin.mjs is missing"
  node excel/tools/addin.mjs check-manifest
else printf 'SKIPPED: excel/manifest.xml (added by the add-in build row)\n'; fi
step "Excel: custom functions under Node over the wasm module"
[ -f target/wasm/ricemath_paraxial_wasm.wasm ] || fail "required wasm target artifact is missing"
RICEMATH_PARAXIAL_WASM="$PWD/target/wasm/ricemath_paraxial_wasm.wasm" \
  RICEMATH_PARAXIAL_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs build target/excel/dist
else printf 'SKIPPED: excel/tools/addin.mjs (added by the add-in build row)\n'; fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - EXCEL_START))"

R_START=$SECONDS
step "R: build the package and replay fixtures"
test -f target/release/libricemath_paraxial_capi.so || fail "required capi shared library is missing"
mkdir -p target/r/lib
cargo run --offline --locked $J --quiet -p ricemath-paraxial-wasm --example fixture_results > target/r/fixture_results.tsv
RICEMATH_CAPI_INCLUDE="$PWD/capi/include" RICEMATH_CAPI_LIBDIR="$PWD/target/release" \
  R CMD INSTALL --no-multiarch --library="$PWD/target/r/lib" r
RICEMATH_PARAXIAL_RESULTS="$PWD/target/r/fixture_results.tsv" \
  R_LIBS="$PWD/target/r/lib" \
  LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
  Rscript --vanilla -e 'results <- as.data.frame(testthat::test_dir("r/tests/testthat", stop_on_failure = TRUE)); failed <- sum(results$failed) + sum(results$error); if (failed > 0) quit(status = 1)'
printf 'R steps: %s seconds\n' "$((SECONDS - R_START))"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
