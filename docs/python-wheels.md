# pyrmathparaxial wheels

## Platforms

The workflow [wheels.yml](../.github/workflows/wheels.yml) builds these wheels with maturin.

| Operating system | CPU | Wheel platform tag | Python and ABI tag | Build runner |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux_2_28_x86_64` | `cp311-abi3` | `ubuntu-24.04` |
| Linux (glibc) | aarch64 | `manylinux_2_28_aarch64` | `cp311-abi3` | `ubuntu-24.04-arm` |
| macOS | x86_64 | `macosx_*_x86_64` | `cp311-abi3` | `macos-15-intel` |
| macOS | arm64 | `macosx_*_arm64` | `cp311-abi3` | `macos-15` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` | `windows-2022` |

The Linux build uses the `manylinux` setting `2_28`, which means glibc 2.28.
The workflow and `pyproject.toml` set no minimum macOS version.
The workflow builds no `musllinux` wheel.

## Contents of a wheel

- `pyrmathparaxial._native_pyo3`: the compiled pyo3 module.
- `pyrmathparaxial/_lib/`: the shared C library.
- The `ctypes` layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and `_library.py`.
- Type information: `__init__.pyi` and `py.typed`.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`.

The wheel does not contain the tests, the examples or the pyo3 source code.

## Runtime dependencies

There are none. The package uses only the Python standard library.

## Source distribution

The workflow builds no source distribution.
To build from source, use a clone of the repository.
The [install guide](python-install.md) gives the procedure.

## How a release is made

The workflow `wheels.yml` starts on a tag that matches `v*`. A person can also start it by hand.
For each platform, it builds the wheel and installs it.
Then it replays the test data through the pyo3 module.
It keeps the wheels as workflow artifacts.
The workflow has no publish step and uses no secret.
A person uploads the wheels to PyPI by hand.
