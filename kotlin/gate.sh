#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the examples of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
kotlinc_dir=$(dirname "$(readlink -f "$(command -v kotlinc)")")
stdlib="$kotlinc_dir/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $kotlinc_dir/../lib" >&2; exit 1; }
python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-paraxial-capi
out=target/kotlin
lib="$PWD/target/release/libricemath_paraxial_capi.so"
rm -rf "$out"
mkdir -p "$out/java" "$out/main" "$out/test" "$out/example"
javac --release 22 -Xlint:all -Werror -d "$out/java" $(find java/src/main/java -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/main" $(find kotlin/src/main/kotlin -name '*.kt')
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/test" $(find kotlin/src/test/kotlin -name '*.kt')
cp="$out/java:$out/main:$out/test:$stdlib"
run() { java --enable-native-access=ALL-UNNAMED -Dricemath.paraxial.lib="$lib" -Dricemath.root="$PWD" -cp "$1" "${@:2}"; }
for name in coverage replay errors page; do
  run "$cp" com.ricemath.paraxial.kotlin.TestMainKt "$name"
done
# The examples of the page: each kotlin block is compiled and run, and its output is the text block after it.
awk -v dir="$out/example" '
  /^```kotlin$/ { n++; mode = "k"; file = sprintf("%s/Example%d.kt", dir, n); next }
  /^```text$/ && n > 0 { mode = "t"; file = sprintf("%s/Example%d.txt", dir, n); next }
  /^```$/ { mode = ""; next }
  mode != "" { print > file }
' kotlin/README.md
count=$(find "$out/example" -name 'Example*.kt' | wc -l)
[ "$count" -ge 1 ] || { echo "Kotlin: the page has no example" >&2; exit 1; }
for i in $(seq 1 "$count"); do
  mkdir -p "$out/example/classes$i"
  kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/example/classes$i" "$out/example/Example$i.kt"
  run "$cp:$out/example/classes$i" "Example${i}Kt" > "$out/example/actual$i.txt"
  diff "$out/example/Example$i.txt" "$out/example/actual$i.txt" || { echo "Kotlin: the output of example $i differs from the page" >&2; exit 1; }
done
echo "Kotlin: tests and $count examples passed"
