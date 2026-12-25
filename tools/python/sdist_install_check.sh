#!/usr/bin/env bash
# Install the pyrmathparaxial source package with no built C library and run the replay on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <replay results file>
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <sdist folder> <results file>" >&2; exit 2; }
repo=$(cd "$(dirname "$0")/../.." && pwd)
sdist_dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$results" ] || { echo "no results file: $results" >&2; exit 2; }
shopt -s nullglob
archives=("$sdist_dir"/pyrmathparaxial-*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "expected one source package in $sdist_dir" >&2; exit 1; }
work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'rm -rf "$work"' EXIT
unset RICEMATH_PARAXIAL_LIB PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --no-deps --no-build-isolation --quiet "${archives[0]}"
else
  # maturin is only a program: build the wheel from the unpacked archive.
  mkdir "$work/src"
  tar -xzf "${archives[0]}" -C "$work/src"
  (cd "$work"/src/pyrmathparaxial-* && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index --quiet "$work"/wheels/pyrmathparaxial-*.whl
fi
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$site/pyrmathparaxial/_lib" ]; then
  echo "the install holds _lib/: the source package carries a built C library" >&2
  exit 1
fi
mkdir "$work/run"
cd "$work/run"
"$py" - <<'PY'
from pathlib import Path

import pyrmathparaxial as _package
from pyrmathparaxial import _native

del _package
library = Path(_native.LIB._name).resolve()
module = Path(_native._module_file()).resolve()
if library != module:
    raise SystemExit(f"the ctypes layer loaded {library}, not the module file {module}")
print(f"ctypes layer loaded the module file {library}")
PY
PYRMATHPARAXIAL_REQUIRE_PYO3=1 RICEMATH_PARAXIAL_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider --rootdir . "$repo/python/tests/test_replay.py"
