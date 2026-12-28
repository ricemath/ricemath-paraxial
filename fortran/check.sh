#!/usr/bin/env bash
# Build and test the Fortran binding against the release build of the C library (target/release).
# Run from anywhere after: cargo build --release -p ricemath-paraxial-capi
set -euo pipefail
export PATH="$PATH:$HOME/.local/rlang/bin"
root="$(cd "$(dirname "$0")/.." && pwd)"
for tool in gfortran fpm; do
  command -v "$tool" >/dev/null 2>&1 || { printf 'fortran: %s not installed, check skipped\n' "$tool"; exit 0; }
done
test -f "$root/target/release/libricemath_paraxial_capi.so" || { printf 'fortran: ERROR: build the C library first\n' >&2; exit 1; }
cd "$root/fortran"
export LD_LIBRARY_PATH="$root/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_FIXTURES="$root/tests/fixtures"
# Optional first argument: the name of one test program (for example check_uncertain).
fpm test ${1:+"$1"} --flag "-std=f2018 -Wall -Wextra -Werror -fcheck=all" --link-flag "-L$root/target/release"
bash "$root/fortran/test/check_readme_example.sh"
