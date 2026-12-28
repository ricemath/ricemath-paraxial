#!/usr/bin/env bash
# The gate of the PHP package. It works alone in a new clone.
set -euo pipefail
case "${BASH_SOURCE[0]}" in */*) here="${BASH_SOURCE[0]%/*}" ;; *) here=. ;; esac
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "ERROR: PHP is older than 8.2"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "ERROR: the PHP extension ffi is not loaded"; exit 1; }

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-paraxial-capi
LIB="$PWD/target/release/libricemath_paraxial_capi.so"
test -f "$LIB"
# The replay data are the files that the Java step reads: tests/fixtures/values.tsv,
# tests/fixtures/values_f32.tsv and tests/data/modes.tsv. They are in the repository.
mkdir -p target/php

while IFS= read -r -d '' file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' -print0)

for t in coverage replay errors loader page; do
  RICEMATH_PARAXIAL_LIB="$LIB" php -d ffi.enable=1 -d display_errors=1 "php/tests/$t.php"
done
echo "PHP: gate passed"
