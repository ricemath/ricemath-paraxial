#!/usr/bin/env bash
# Build and test the COBOL binding against the release build of the C library (target/release).
# Run from anywhere after: cargo build --release -p ricemath-paraxial-capi
# Needs cobc, GnuCOBOL 3 or later. With no cobc the script fails; it never skips.
# Usage: cobol/check.sh [program ...]   (default: every program under cobol/tests)
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
command -v cobc >/dev/null 2>&1 || { printf 'cobol: ERROR: required tool cobc (GnuCOBOL 3 or later) is not installed\n' >&2; exit 1; }
major="$(cobc --version | head -n 1 | sed -n 's/.* \([0-9][0-9]*\)\.[0-9].*/\1/p')"
[ -n "$major" ] && [ "$major" -ge 3 ] || { printf 'cobol: ERROR: cobc is older than GnuCOBOL 3\n' >&2; exit 1; }
lib="$root/target/release"
test -f "$lib/libricemath_paraxial_capi.so" || { printf 'cobol: ERROR: build the C library first\n' >&2; exit 1; }
build="$root/target/cobol"
mkdir -p "$build"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_FIXTURES="$root/tests/fixtures"
cd "$root/cobol"
if [ "$#" -gt 0 ]; then programs=("$@"); else programs=(tests/*.cob); fi
for src in "${programs[@]}"; do
  name="$(basename "$src" .cob)"
  case "$name" in replay_dispatch*) continue ;; esac
  extra=()
  [ "$name" = replay ] && extra=(tests/replay_dispatch.cob)
  printf 'cobol: %s\n' "$name"
  cobc -x -static -Wall -I copybooks -o "$build/$name" "$src" "${extra[@]}" \
    -L "$lib" -l ricemath_paraxial_capi -Q "-Wl,-rpath,$lib"
  "$build/$name"
done
