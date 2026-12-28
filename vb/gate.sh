#!/usr/bin/env bash
# The gate of the Visual Basic package. It works alone in a new clone.
set -euo pipefail
case "${BASH_SOURCE[0]}" in */*) here="${BASH_SOURCE[0]%/*}" ;; *) here=. ;; esac
cd "$here/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

cargo build --release --offline --locked -p ricemath-paraxial-capi
LIB="$PWD/target/release/libricemath_paraxial_capi.so"
test -f "$LIB" || { echo "ERROR: Visual Basic: $LIB is missing"; exit 1; }
# The replay data are the files that the C# tests read: tests/fixtures/values.tsv,
# tests/fixtures/values_f32.tsv. They are in the repository, so no command writes them here.
test -f tests/fixtures/values.tsv && test -f tests/fixtures/values_f32.tsv

# A new empty package source: the restore never needs the network.
rm -rf target/vb/nosrc
mkdir -p target/vb/nosrc
for project in vb/example/Example.vbproj vb/tests/RiceMath.Paraxial.Vb.Tests.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$project" --no-restore -c Release -warnaserror
done

export RICEMATH_PARAXIAL_LIB="$LIB"
dotnet target/vb/bin/RiceMath.Paraxial.Vb.Tests/Release/net10.0/RiceMath.Paraxial.Vb.Tests.dll

# The example and its output are on the page. Run the example and compare both.
dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example.out
python3 -I - target/vb/example.out <<'PY'
import re, sys
page = open("vb/README.md", encoding="utf-8").read()
m = re.search(r"```vb\n(.*?)```\n\n```text\n(.*?)```", page, re.S)
if not m:
    sys.exit("ERROR: Visual Basic: vb/README.md has no example with its output")
if m.group(1) != open("vb/example/Program.vb", encoding="utf-8").read():
    sys.exit("ERROR: Visual Basic: the example on the page is not vb/example/Program.vb")
if m.group(2) != open(sys.argv[1], encoding="utf-8").read():
    sys.exit("ERROR: Visual Basic: the output of the example is not the output on the page")
print("Visual Basic: the example and its output match the page")
PY
python3 -I tools/check_pages.py
echo "Visual Basic: gate passed"
