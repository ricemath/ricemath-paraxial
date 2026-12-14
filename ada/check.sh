#!/usr/bin/env bash
# Run from the repository root. All generated files stay under target/ada.
set -euo pipefail
export ADA_BUILD_ROOT="$PWD/target/ada"
skip() { printf 'SKIPPED: %s\n' "$1"; }

printf '\n== Ada: build with warnings as errors\n'
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/ricemath_paraxial.gpr
else
  skip gprbuild
fi

printf '\n== Ada: gnatformat --check\n'
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  nice -n 10 gnatformat --check ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
else
  skip gnatformat
fi

printf '\n== Ada: gnatcheck\n'
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  nice -n 10 gnatcheck -P ada/ricemath_paraxial.gpr \
    -U -o="$ADA_BUILD_ROOT/gnatcheck.out" -rules -from=ada/gnatcheck.rules
else
  skip gnatcheck
fi

printf '\n== Ada: SPARK silver (absence of runtime errors), level 2\n'
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_paraxial.gpr -j2 \
    --level=2 --mode=prove --checks-as-errors=on --warnings=error
else
  skip gnatprove
fi

printf '\n== Ada: AUnit tests for Float and Long_Float\n'
if command -v gprbuild >/dev/null 2>&1 && command -v gprls >/dev/null 2>&1 \
  && gprls -aP/usr/share/gpr -P aunit >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/tests/tests.gpr
  "$ADA_BUILD_ROOT/bin/check_api"
else
  skip AUnit
fi
