#!/usr/bin/env bash
# The gate of the Swift package. It works alone in a new clone.
set -euo pipefail
case "${BASH_SOURCE[0]}" in */*) here="${BASH_SOURCE[0]%/*}" ;; *) here=. ;; esac
cd "$here/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-paraxial-capi
lib_dir="$PWD/target/release"
test -f "$lib_dir/libricemath_paraxial_capi.so"
# The replay data are the files that the Java step reads: tests/fixtures/values.tsv,
# tests/fixtures/values_f32.tsv and tests/data/modes.tsv. They are in the repository.
out="$PWD/target/swift"
mkdir -p "$out/example"
flags=(--package-path swift --scratch-path "$out" -Xlinker -L"$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir"
  -Xswiftc -warnings-as-errors)

swift test "${flags[@]}" 2>&1 | tee "$out/test.log"
executed=$(grep -E 'Executed [0-9]+ tests?, with' "$out/test.log" | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')
[ -n "$executed" ] && [ "$executed" -gt 0 ] || { echo "Swift: no test was executed" >&2; exit 1; }
if grep -Eq 'skipped|with [1-9][0-9]* failures?' "$out/test.log"; then
  echo "Swift: a test was skipped or failed" >&2
  exit 1
fi

# The example of the page: the swift block is the program, the text block after it is its output.
awk -v dir="$out/example" '
  /^```swift$/ { n++; mode = "s"; file = sprintf("%s/main%d.swift", dir, n); next }
  /^```text$/ && n > 0 { mode = "t"; file = sprintf("%s/out%d.txt", dir, n); next }
  /^```$/ { mode = ""; next }
  mode != "" { print > file }
' swift/README.md
[ -f "$out/example/main1.swift" ] || { echo "Swift: the page has no example" >&2; exit 1; }
diff "$out/example/main1.swift" swift/Sources/RiceMathParaxialExample/main.swift \
  || { echo "Swift: the example of the page is not the example program" >&2; exit 1; }
swift run "${flags[@]}" RiceMathParaxialExample > "$out/example/actual1.txt"
diff "$out/example/out1.txt" "$out/example/actual1.txt" \
  || { echo "Swift: the output of the example differs from the page" >&2; exit 1; }
echo "Swift: $executed tests and the example of the page passed"
