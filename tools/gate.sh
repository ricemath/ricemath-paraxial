#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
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

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove \
  python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
# maturin: the program on PATH (pipx, cargo install, pip) or else the Python module.
command -v maturin >/dev/null 2>&1 || python3 -c 'import maturin' >/dev/null 2>&1 \
  || fail "required Python module maturin is missing (no maturin program on PATH either)"
run_maturin() { command -v maturin >/dev/null 2>&1 && { maturin "$@"; return; }; python3 -m maturin "$@"; }
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step() { printf '\n== %s\n' "$*"; }

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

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
FOLDERS = ("src/", "tests/", "examples/")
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

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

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
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /d <<cut 13 chars by kit>>
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev <<cut 9 chars by kit>>
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --qui
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 20788 bytes)
