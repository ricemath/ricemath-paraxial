#!/usr/bin/env bash
# Build the WebAssembly module and copy it and the licence files into wasm/js/ for `npm pack` and `npm publish`.
# The copied files are git-ignored (.gitignore).
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/.." && pwd)
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path "$here/Cargo.toml"
target_dir=${CARGO_TARGET_DIR:-$root/target}
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_paraxial_wasm.wasm" "$here/js/paraxial.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$here/js/$f"; done
echo "wasm/js: paraxial.wasm LICENSE-MIT LICENSE-APACHE NOTICE copied"
