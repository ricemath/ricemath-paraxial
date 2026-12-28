#!/usr/bin/env bash
# Takes the program of the "## Example" section of fortran/README.md, compiles it with gfortran against
# the release C library (target/release), runs it and compares its output with the text block below it.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
readme="$root/fortran/README.md"
lib="$root/target/release/libricemath_paraxial_capi.so"
command -v gfortran >/dev/null 2>&1 || { printf 'readme example: gfortran not installed, check skipped\n'; exit 0; }
test -f "$lib" || { printf 'readme example: ERROR: build the C library first\n' >&2; exit 1; }
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Extract the first fortran block and the first text block after the "## Example" heading.
awk -v dir="$work" '
  /^## Example$/ { in_sec = 1; next }
  in_sec && /^## / { in_sec = 0 }
  in_sec && /^```fortran$/ && !got_prog { mode = "prog"; got_prog = 1; next }
  in_sec && /^```text$/ && !got_out { mode = "out"; got_out = 1; next }
  mode != "" && /^```$/ { mode = ""; next }
  mode == "prog" { print > (dir "/paraxial_example.f90") }
  mode == "out" { print > (dir "/expected.txt") }
' "$readme"
test -s "$work/paraxial_example.f90" || { printf 'readme example: no fortran block under ## Example\n' >&2; exit 1; }
test -s "$work/expected.txt" || { printf 'readme example: no text block under ## Example\n' >&2; exit 1; }

cd "$work"
gfortran -std=f2018 -Wall -Wextra -Werror -fcheck=all -o "$work/example" \
  "$root/fortran/src/ricemath_paraxial.f90" "$work/paraxial_example.f90" \
  -L"$root/target/release" -lricemath_paraxial_capi
LD_LIBRARY_PATH="$root/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/example" > "$work/actual.txt"
if ! diff -u "$work/expected.txt" "$work/actual.txt"; then
  printf 'readme example: output differs from the block in fortran/README.md\n' >&2
  exit 1
fi
printf 'readme example: program compiles, runs and prints the block\n'
