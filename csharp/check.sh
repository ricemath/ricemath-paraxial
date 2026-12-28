#!/usr/bin/env bash
# Packs the NuGet package for this platform into target/csharp/nupkg-*, checks its metadata and
# runs the C# replay against it. The only package source is that local folder, and no library
# variable is set. Run from anywhere after `cargo build --release -p ricemath-paraxial-capi`.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
unset RICEMATH_PARAXIAL_LIB

python3 -I csharp/check_workflow.py .github/workflows/nuget.yml

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
test -n "$version"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) rid=linux-x64; file=libricemath_paraxial_capi.so ;;
  Linux-aarch64) rid=linux-arm64; file=libricemath_paraxial_capi.so ;;
  Darwin-x86_64) rid=osx-x64; file=libricemath_paraxial_capi.dylib ;;
  Darwin-arm64) rid=osx-arm64; file=libricemath_paraxial_capi.dylib ;;
  MINGW*-x86_64 | MSYS*-x86_64) rid=win-x64; file=ricemath_paraxial_capi.dll ;;
  *) echo "csharp/check.sh: unknown platform $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac

# A new empty folder for each run, so no old package or cache is used.
mkdir -p target/csharp
work=$(mktemp -d "$PWD/target/csharp/pack-XXXXXX")
stage=$work/stage
out=$work/nupkg
mkdir -p "$stage/runtimes/$rid/native" "$out" "$work/packages"
cp "target/release/$file" "$stage/runtimes/$rid/native/$file"

dotnet pack csharp/src/RiceMath.Paraxial.csproj -c Release -o "$out" -p:NativeStage="$stage"
python3 -I csharp/check_package.py "$out/RiceMath.Paraxial.$version.nupkg" "$version" "runtimes/$rid/native/$file"

project=csharp/package-tests/RiceMath.Paraxial.PackageTests.csproj
dotnet restore "$project" --source "$out" --packages "$work/packages" -p:PackageUnderTestVersion="$version"
dotnet build "$project" --no-restore -c Release -p:PackageUnderTestVersion="$version"
dotnet target/csharp/bin/RiceMath.Paraxial.PackageTests/Release/net10.0/RiceMath.Paraxial.PackageTests.dll
