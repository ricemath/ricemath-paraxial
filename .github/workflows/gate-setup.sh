#!/usr/bin/env bash
# Installs on a GitHub runner each tool that the prerequisite block of tools/gate.sh needs.
# Downloads stay here: tools/gate.sh is offline.
set -euo pipefail
sudo apt-get update
sudo apt-get install -y build-essential gcc-aarch64-linux-gnu qemu-user clang-tidy cppcheck gnucobol gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl octave perltidy python3-venv r-base-dev r-cran-testthat wine wine64 openjdk-22-jdk dotnet-sdk-10.0
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 maturin==1.16.0 pyright==1.1.414
python3 -m pip install --user --break-system-packages miss_hit==0.9.44
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path wasm/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
