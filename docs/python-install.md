# Install pyrmathparaxial

## Python versions and wheels

`pyrmathparaxial` needs CPython 3.11 or later (`requires-python = ">=3.11"`).
The wheels use the stable ABI. Their tag is `cp311-abi3`.
One wheel for each platform serves all these Python versions.
The [wheel notes](python-wheels.md) list the platforms.

## Install in a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathparaxial
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathparaxial
```

## Check the installation

Run this code. It prints `4.963`.

```python
import pyrmathparaxial as rp

print(f"{rp.rayleigh_range(1e-3, 633e-9, 1.0):.3f}")
```

## Build from source

Use this procedure when no wheel matches your platform.
You need a clone of the [repository](https://github.com/ricemath/ricemath-paraxial).

1. Install the `stable` Rust toolchain, as [rust-toolchain.toml](../rust-toolchain.toml) says.
2. Make sure that your Rust version is 1.85 or later.
3. Activate a virtual environment.
4. Install maturin with `pip install "maturin>=1.9,<2"`.
5. Run the commands below in a bash shell, from the root of the clone.

The two `cargo fetch` commands download the Rust crates for the offline build.
The `cargo build`, copy and `maturin build` commands follow `tools/gate.sh`.

```sh
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
cargo build --offline --locked --release -p ricemath-paraxial-capi
mkdir -p python/pyrmathparaxial/_lib
cp target/release/libricemath_paraxial_capi.so python/pyrmathparaxial/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
(cd python && maturin build --release --offline --locked --target-dir ../target/pyo3 --out ../target/pyo3-wheels)
pip install --no-deps --no-index target/pyo3-wheels/pyrmathparaxial-*.whl
```

The library file name above is for Linux.
On macOS, copy `libricemath_paraxial_capi.dylib`.
On Windows, copy `ricemath_paraxial_capi.dll`.

## Use a library that you built

The package uses its compiled pyo3 module first.
When that module does not import, the package loads the C library with `ctypes`.
In this case, set `RICEMATH_PARAXIAL_LIB` to the full path of your C library.
The package then tries only that file.
The variable has no effect when the pyo3 module imports.

Without the variable, the package looks in `pyrmathparaxial/_lib/` first.
If that file is not there, it looks in `target/release/` of a source checkout.

## When no library is found

The import raises `LibraryNotFoundError`, which is an `OSError`.
The message has this form:

```text
Cannot load RICEMATH_PARAXIAL_LIB=None; wheel location: <file>; default location: <file>
```

Build the C library, or set `RICEMATH_PARAXIAL_LIB` to the correct file.

## Uninstall

```sh
pip uninstall pyrmathparaxial
```
