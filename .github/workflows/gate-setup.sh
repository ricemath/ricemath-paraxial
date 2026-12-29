#!/usr/bin/env bash
# Fetch what the offline gate needs from the repository. The tools come from the shared gate image.
set -euo pipefail
cd "$(dirname "$0")/../.."
for lock in $(git ls-files '*Cargo.lock'); do
  folder=$(dirname "$lock")
  cargo fetch --locked --manifest-path "$folder/Cargo.toml"
done
core_version=$(sed -n 's/^num_core = { package = "ricemath-core", version = "\([^"]*\)".*/\1/p' Cargo.toml)
fetch_dir=$(mktemp -d)
trap 'rm -rf "$fetch_dir"' EXIT
mkdir -p "$fetch_dir/src"
printf '[workspace]\n\n[package]\nname = "ricemath-core-fetch"\nversion = "0.0.0"\nedition = "2024"\n\n[dependencies]\nricemath-core = "%s"\n' "$core_version" > "$fetch_dir/Cargo.toml"
: > "$fetch_dir/src/lib.rs"
cargo fetch --manifest-path "$fetch_dir/Cargo.toml"
