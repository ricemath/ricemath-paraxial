#!/usr/bin/env bash
# Packs RiceMath.Paraxial into target/csharp/pkg, checks the metadata, then builds and runs the fixture
# replay against that package with no other package source and no library variable. Run by tools/gate.sh
# and nuget.yml.
# Usage: csharp/pack.sh [native-dir]   native-dir holds <rid>/native/<library file> for each platform;
# with no argument the library of this platform in target/release is used.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/target/csharp"
command -v dotnet >/dev/null 2>&1 || { echo "csharp/pack.sh: required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
unset RICEMATH_PARAXIAL_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$version" ] || { echo "csharp/pack.sh: no version in Cargo.toml" >&2; exit 1; }
proj_version=$(sed -n 's|.*<Version>\(.*\)</Version>.*|\1|p' csharp/src/RiceMath.Paraxial.csproj)
[ "$proj_version" = "$version" ] || { echo "csharp/pack.sh: csproj version $proj_version differs from Cargo.toml $version" >&2; exit 1; }

native="${1:-}"
if [ -z "$native" ]; then
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) rid=linux-x64; file=libricemath_paraxial_capi.so ;;
    Linux-aarch64|Linux-arm64) rid=linux-arm64; file=libricemath_paraxial_capi.so ;;
    Darwin-x86_64) rid=osx-x64; file=libricemath_paraxial_capi.dylib ;;
    Darwin-arm64) rid=osx-arm64; file=libricemath_paraxial_capi.dylib ;;
    MINGW*-x86_64|MSYS*-x86_64) rid=win-x64; file=ricemath_paraxial_capi.dll ;;
    *) echo "csharp/pack.sh: unknown platform $(uname -s)-$(uname -m)" >&2; exit 1 ;;
  esac
  [ -f "target/release/$file" ] || { echo "csharp/pack.sh: build the C library first (target/release/$file)" >&2; exit 1; }
  native="$out/native"
  rm -rf "$native"
  mkdir -p "$native/$rid/native"
  cp "target/release/$file" "$native/$rid/native/"
fi
native="$(cd "$native" && pwd)"

rm -rf "$out/pkg" "$out/pkgcache"
mkdir -p "$out/pkg"
dotnet pack csharp/src/RiceMath.Paraxial.csproj -c Release -p:NativeDir="$native" -o "$out/pkg"
nupkg="$out/pkg/RiceMath.Paraxial.$version.nupkg"
[ -f "$nupkg" ] || { echo "csharp/pack.sh: $nupkg was not made" >&2; exit 1; }

# Metadata and contents of the package: one required entry for each native file.
required=()
for dir in "$native"/*/native; do
  rid=$(basename "$(dirname "$dir")")
  for f in "$dir"/*; do required+=("runtimes/$rid/native/$(basename "$f")"); done
done
python3 -I csharp/check_package.py "$nupkg" "$version" "${required[@]}"

# Replay against the package: the folder of the package is the only package source.
project=csharp/package-tests/RiceMath.Paraxial.PackageTests.csproj
dotnet restore "$project" --source "$out/pkg" --packages "$out/pkgcache" -p:PackageUnderTestVersion="$version"
dotnet build "$project" --no-restore -c Release -p:PackageUnderTestVersion="$version"
dotnet target/csharp/bin/RiceMath.Paraxial.PackageTests/Release/net10.0/RiceMath.Paraxial.PackageTests.dll
