# Python package (pyo3 module and ctypes layer)

## Status

`python/pyrmathparaxial/` is the import package `pyrmathparaxial`. The wheel uses the compiled
pyo3 module: each platform wheel holds the compiled pyo3 module `pyrmathparaxial._native_pyo3`
(built by maturin from `python/pyo3/`, stable ABI `abi3`, CPython 3.11 and later), and
`import pyrmathparaxial` uses it. The wheel also holds the ctypes layer: the Python files
`_native.py`, `_functions.py` and `_errors.py` and the shared C library in `pyrmathparaxial/_lib/`.
The package uses the ctypes layer only when the pyo3 module cannot be imported (for example a
source checkout on `PYTHONPATH` without a built module). Both layers have the same public names,
signatures and error classes. At runtime the package uses the Python standard library only.

## Install

```sh
pip install pyrmathparaxial
```

```python
import pyrmathparaxial
```

The package needs CPython 3.11 or later.
There are wheels for Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
Each wheel is for one platform (`cp311-abi3-<platform>`). A wheel is never `-any`.

### Build from source

Build the C library. Copy the library and the licence files into `python/`. Then run maturin.
Git ignores these copies. These are the same commands as in `tools/gate.sh`.
The library file name in these commands is for Linux.

```sh
cargo build --offline --locked -p ricemath-paraxial-capi --release
mkdir -p python/pyrmathparaxial/_lib
cp target/release/libricemath_paraxial_capi.so python/pyrmathparaxial/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
(cd python && python3 -m maturin build --release --offline --locked --target-dir ../target/pyo3 --out ../target/pyo3-wheels)
```

`.github/workflows/wheels.yml` builds the same wheel with maturin-action for the platforms above.
It replays the fixtures through the installed pyo3 module. It has no publish step and no secret.

## Why ctypes

`ctypes` calls the existing C ABI without a Python extension build or an extra
runtime dependency. The C library computes the results; Python supplies typed
values and copies each call's result or error detail into Python objects.
The same shared library can serve Python and other C callers.

## Setup

From the repository root, build the C library, then run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-paraxial-capi --release
PYTHONPATH=python python3 python/examples/example.py
```

The default library is under `target/release/`: `libricemath_paraxial_capi.so`
on Linux, `libricemath_paraxial_capi.dylib` on macOS, or
`ricemath_paraxial_capi.dll` on Windows. Set `RICEMATH_PARAXIAL_LIB` to select a
specific shared library, keeping `PYTHONPATH` pointed at the `python` directory:

```sh
PYTHONPATH=python RICEMATH_PARAXIAL_LIB=/absolute/path/libricemath_paraxial_capi.so python3 python/examples/example.py
```

The override is resolved at import time. An unavailable library raises
`LibraryNotFoundError` with the override, the wheel location and the default
lookup location. The lookup order is `RICEMATH_PARAXIAL_LIB` (when set, the only
candidate), then `_lib/` next to `_native.py` (installed wheel), then `target/release/`.
`pyrmathparaxial.__version__` reports the loaded C library's version.
The [C library document](c-api.md) describes its build modes and ABI.

## API

Import with `import pyrmathparaxial as rp`. Functions accept positional or
keyword arguments with the names in their Python signatures. Use consistent
length units, inverse length for curvature, radians for angles, and vacuum
wavelength unless the function's core convention says otherwise. Light travels
along increasing z; mirrors are unfolded; q = z + i zR. The
[specifications](../spec/) define the input domains and sign conventions.

Each function below has two public names: the unsuffixed function computes in
f64; `_f32` rounds inputs to f32 and computes in f32. Both return Python floats
or the same immutable dataclass types. The C output and detail arguments are
managed by the wrapper and are omitted from Python calls. `system_matrix`
accepts a sequence of `RayMatrix` values in the order encountered by light.
`mirror_spot_radii` returns two mirror radii; `mode_matching_distances` returns
the two distances as a tuple.

| Python function | C function | Python result |
|---|---|---|
| `propagation` | `rm_paraxial_propagation` | `RayMatrix` |
| `propagation_f32` | `rm_paraxial_propagation_f32` | `RayMatrix` |
| `thin_lens` | `rm_paraxial_thin_lens` | `RayMatrix` |
| `thin_lens_f32` | `rm_paraxial_thin_lens_f32` | `RayMatrix` |
| `curved_mirror` | `rm_paraxial_curved_mirror` | `RayMatrix` |
| `curved_mirror_f32` | `rm_paraxial_curved_mirror_f32` | `RayMatrix` |
| `curved_interface` | `rm_paraxial_curved_interface` | `RayMatrix` |
| `curved_interface_f32` | `rm_paraxial_curved_interface_f32` | `RayMatrix` |
| `compose` | `rm_paraxial_compose` | `RayMatrix` |
| `compose_f32` | `rm_paraxial_compose_f32` | `RayMatrix` |
| `trace_ray` | `rm_paraxial_trace_ray` | `Ray` |
| `trace_ray_f32` | `rm_paraxial_trace_ray_f32` | `Ray` |
| `determinant` | `rm_paraxial_determinant` | `float` |
| `determinant_f32` | `rm_paraxial_determinant_f32` | `float` |
| `rayleigh_range` | `rm_paraxial_rayleigh_range` | `float` |
| `rayleigh_range_f32` | `rm_paraxial_rayleigh_range_f32` | `float` |
| `beam_radius` | `rm_paraxial_beam_radius` | `float` |
| `beam_radius_f32` | `rm_paraxial_beam_radius_f32` | `float` |
| `wavefront_curvature` | `rm_paraxial_wavefront_curvature` | `float` |
| `wavefront_curvature_f32` | `rm_paraxial_wavefront_curvature_f32` | `float` |
| `gouy_phase` | `rm_paraxial_gouy_phase` | `float` |
| `gouy_phase_f32` | `rm_paraxial_gouy_phase_f32` | `float` |
| `divergence_half_angle` | `rm_paraxial_divergence_half_angle` | `float` |
| `divergence_half_angle_f32` | `rm_paraxial_divergence_half_angle_f32` | `float` |
| `waist_from_beam` | `rm_paraxial_waist_from_beam` | `Waist` |
| `waist_from_beam_f32` | `rm_paraxial_waist_from_beam_f32` | `Waist` |
| `transform_q` | `rm_paraxial_transform_q` | `Complex` |
| `transform_q_f32` | `rm_paraxial_transform_q_f32` | `Complex` |
| `waist_after_system` | `rm_paraxial_waist_after_system` | `Waist` |
| `waist_after_system_f32` | `rm_paraxial_waist_after_system_f32` | `Waist` |
| `g_parameter` | `rm_paraxial_g_parameter` | `float` |
| `g_parameter_f32` | `rm_paraxial_g_parameter_f32` | `float` |
| `cavity_waist` | `rm_paraxial_cavity_waist` | `Waist` |
| `cavity_waist_f32` | `rm_paraxial_cavity_waist_f32` | `Waist` |
| `gouy_phase_one_pass` | `rm_paraxial_gouy_phase_one_pass` | `float` |
| `gouy_phase_one_pass_f32` | `rm_paraxial_gouy_phase_one_pass_f32` | `float` |
| `thick_lens_matrix` | `rm_paraxial_thick_lens_matrix` | `RayMatrix` |
| `thick_lens_matrix_f32` | `rm_paraxial_thick_lens_matrix_f32` | `RayMatrix` |
| `thick_lens_focal_length` | `rm_paraxial_thick_lens_focal_length` | `float` |
| `thick_lens_focal_length_f32` | `rm_paraxial_thick_lens_focal_length_f32` | `float` |
| `thin_lens_image` | `rm_paraxial_thin_lens_image` | `Image` |
| `thin_lens_image_f32` | `rm_paraxial_thin_lens_image_f32` | `Image` |
| `cardinal_points` | `rm_paraxial_cardinal_points` | `CardinalPoints` |
| `cardinal_points_f32` | `rm_paraxial_cardinal_points_f32` | `CardinalPoints` |
| `surface_seidel` | `rm_paraxial_surface_seidel` | `SeidelSums` |
| `surface_seidel_f32` | `rm_paraxial_surface_seidel_f32` | `SeidelSums` |
| `grin_medium` | `rm_paraxial_grin_medium` | `RayMatrix` |
| `grin_medium_f32` | `rm_paraxial_grin_medium_f32` | `RayMatrix` |
| `real_refract` | `rm_paraxial_real_refract` | `Ray` |
| `real_refract_f32` | `rm_paraxial_real_refract_f32` | `Ray` |
| `real_transfer` | `rm_paraxial_real_transfer` | `Ray` |
| `real_transfer_f32` | `rm_paraxial_real_transfer_f32` | `Ray` |
| `abbe_number` | `rm_paraxial_abbe_number` | `float` |
| `abbe_number_f32` | `rm_paraxial_abbe_number_f32` | `float` |
| `partial_dispersion` | `rm_paraxial_partial_dispersion` | `float` |
| `partial_dispersion_f32` | `rm_paraxial_partial_dispersion_f32` | `float` |
| `axial_colour` | `rm_paraxial_axial_colour` | `float` |
| `axial_colour_f32` | `rm_paraxial_axial_colour_f32` | `float` |
| `secondary_spectrum` | `rm_paraxial_secondary_spectrum` | `float` |
| `secondary_spectrum_f32` | `rm_paraxial_secondary_spectrum_f32` | `float` |
| `stop_shift_seidel` | `rm_paraxial_stop_shift_seidel` | `SeidelSums` |
| `stop_shift_seidel_f32` | `rm_paraxial_stop_shift_seidel_f32` | `SeidelSums` |
| `thin_lens_seidel` | `rm_paraxial_thin_lens_seidel` | `SeidelSums` |
| `thin_lens_seidel_f32` | `rm_paraxial_thin_lens_seidel_f32` | `SeidelSums` |
| `best_form_shape` | `rm_paraxial_best_form_shape` | `float` |
| `best_form_shape_f32` | `rm_paraxial_best_form_shape_f32` | `float` |
| `mode_overlap` | `rm_paraxial_mode_overlap` | `float` |
| `mode_overlap_f32` | `rm_paraxial_mode_overlap_f32` | `float` |
| `system_image` | `rm_paraxial_system_image` | `Image` |
| `system_image_f32` | `rm_paraxial_system_image_f32` | `Image` |
| `matrix_from_cardinal` | `rm_paraxial_matrix_from_cardinal` | `RayMatrix` |
| `matrix_from_cardinal_f32` | `rm_paraxial_matrix_from_cardinal_f32` | `RayMatrix` |
| `round_trip_stability` | `rm_paraxial_round_trip_stability` | `float` |
| `round_trip_stability_f32` | `rm_paraxial_round_trip_stability_f32` | `float` |
| `round_trip_q` | `rm_paraxial_round_trip_q` | `Complex` |
| `round_trip_q_f32` | `rm_paraxial_round_trip_q_f32` | `Complex` |
| `round_trip_gouy` | `rm_paraxial_round_trip_gouy` | `float` |
| `round_trip_gouy_f32` | `rm_paraxial_round_trip_gouy_f32` | `float` |
| `mirror_spot_radii` | `rm_paraxial_mirror_spot_radii` | `tuple[float, float]` |
| `mirror_spot_radii_f32` | `rm_paraxial_mirror_spot_radii_f32` | `tuple[float, float]` |
| `mode_matching_distances` | `rm_paraxial_mode_matching_distances` | `tuple[float, float]` |
| `mode_matching_distances_f32` | `rm_paraxial_mode_matching_distances_f32` | `tuple[float, float]` |
| `system_matrix` | `rm_paraxial_system_matrix` | `RayMatrix` |
| `system_matrix_f32` | `rm_paraxial_system_matrix_f32` | `RayMatrix` |
| `hermite_gauss_amplitude` | `rm_paraxial_hermite_gauss_amplitude` | `Complex` |
| `hermite_gauss_amplitude_f32` | `rm_paraxial_hermite_gauss_amplitude_f32` | `Complex` |
| `hermite_gauss_intensity` | `rm_paraxial_hermite_gauss_intensity` | `float` |
| `hermite_gauss_intensity_f32` | `rm_paraxial_hermite_gauss_intensity_f32` | `float` |
| `laguerre_gauss_amplitude` | `rm_paraxial_laguerre_gauss_amplitude` | `Complex` |
| `laguerre_gauss_amplitude_f32` | `rm_paraxial_laguerre_gauss_amplitude_f32` | `Complex` |
| `laguerre_gauss_intensity` | `rm_paraxial_laguerre_gauss_intensity` | `float` |
| `laguerre_gauss_intensity_f32` | `rm_paraxial_laguerre_gauss_intensity_f32` | `float` |
| `elliptical_gauss_amplitude` | `rm_paraxial_elliptical_gauss_amplitude` | `Complex` |
| `elliptical_gauss_amplitude_f32` | `rm_paraxial_elliptical_gauss_amplitude_f32` | `Complex` |

Seven core functions currently have no C exports and therefore no Python
bindings: `rayleigh_range_m2`, `divergence_half_angle_m2`,
`gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `achromat_powers`,
`matrix_power`, and `system_seidel`.

All result dataclasses are frozen. Their fields are Python floats, including
results computed in f32. Construct these types directly for structured inputs:

| Python type | C type (f64; f32 adds `_f32`) | Fields in constructor order |
|---|---|---|
| `RayMatrix` | `rm_paraxial_ray_matrix` | `a`, `b`, `c`, `d` |
| `Ray` | `rm_paraxial_ray` | `height`, `slope` |
| `Complex` | `rm_paraxial_complex` | `re`, `im` |
| `Waist` | `rm_paraxial_waist` | `radius`, `position` |
| `Image` | `rm_paraxial_image` | `distance`, `magnification` |
| `CardinalPoints` | `rm_paraxial_cardinal_points_result` | `power`, `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`, `front_nodal_point`, `back_nodal_point` |
| `SeidelSums` | `rm_paraxial_seidel_sums` | `spherical`, `coma`, `astigmatism`, `petzval`, `distortion` |

Native errors raise one of the following classes. Python signature or conversion
errors can also raise standard Python exceptions such as `TypeError`.

| Public name | Meaning |
|---|---|
| `ParaxialError` | Base exception for native failures |
| `ErrorKind` | Integer enum: `INVALID_INPUT=1`, `NO_VALUE=2`, `NULL_POINTER=3`, `PANIC=4`, `UNKNOWN_ERROR=5` |
| `InvalidInputError` | Invalid input; also a `ValueError` |
| `NoValueError` | Inputs have no finite result; also an `ArithmeticError` |
| `NearLimitWarning` | A measured input lies within two deviations of a limit; a `UserWarning` |
| `NullPointerError` | A required native pointer is null |
| `PanicError` | The C library caught a panic |
| `UnknownError` | Unknown core failure |
| `LibraryNotFoundError` | Library load failed; an `OSError`, outside the `ParaxialError` hierarchy |

Every `ParaxialError` copies these fields from its call's detail:

| Field | Meaning |
|---|---|
| `status` | Full C status code |
| `kind` | `ErrorKind` from the low byte |
| `kind_name` | C error-kind name, such as `invalid_input` |
| `position` | Zero-based C argument position, or `None` when unspecified |
| `name` | Core field name, or the empty string |
| `reason` | C explanation |
| `expected`, `found`, `index` | Optional integers; `None` when the corresponding detail bit is unset |
| `expected_value`, `found_value` | Optional floats; `None` when the corresponding detail bit is unset |

The C argument position and core field name need not identify the same name:
Python hides output pointers and slice lengths. Errors have no stored global
state. A later call cannot overwrite an earlier exception's copied detail.

## Measured inputs

The plain call comes first and does not change; the measured call has the same name and input order.

```python
import pyrmathparaxial as rp

plain = rp.thin_lens(0.1)
measured = rp.thin_lens(Measured(0.1, 0.001))
```

Plain calls do not change. The nominal of the measured result has the same bits as the plain result.
`Measured` is the class of any uncertainty package; the tests use an offline double.

Each function of the ctypes layer also accepts an object with `nominal` and `std_dev` that supports
`+`, `-` and `float *` in place of a float. The plain call is tried first, so plain inputs keep their
exact behaviour. The result has the plain shape with measured fields; a field the library cannot
give is `None` with its reason in `unavailable`. If every field is lost, `NoValueError` is raised.
A `NearLimitWarning` names an input near a limit. A batch (`system_matrix`) rejects measured numbers
with `TypeError`. An object with `correlation(other)` or `covariance(other)` states its links.

## Threads

The C library has no mutable global state. Each Python call creates its own
output values and detail struct. `ctypes.CDLL` releases the interpreter lock
while the C function runs, so native calls from multiple threads can overlap.
Keep caller-owned sequences stable while calls convert their inputs.

`python/tests/test_threads.py` uses `ThreadPoolExecutor(max_workers=8)` to run
all available `R` fixture calls four times at both precisions. It compares each
result bit for bit with a serial run, and compares error class, `status` and
`name`. The test requires completion in under 20 seconds. The seven missing C
exports listed above are excluded by the shared replay helpers.

## Equal bits

Python performs no optics arithmetic. The unsuffixed calls preserve the f64
result bits; `_f32` results are widened exactly to Python's float after the C
calculation. Transcendental operations in the Rust core use `libm`.

`python/tests/test_replay.py` consumes the native Rust fixture-result stream
named by `RICEMATH_PARAXIAL_RESULTS` and checks binary64 transport bits, full
status codes and core field names for exported calls. The gate builds that
stream and runs the Python tests. This checks the wrapper against the Rust
results; the Rust fixture tests separately validate numerical accuracy.

## Example

Run [python/examples/example.py](../python/examples/example.py) as shown above.
It prints the same lines and numeric formats as the
[C example](../capi/examples/example.c). `python/tests/test_example.py` runs the
Python program in a subprocess and compares its complete output with this
nonempty block and with the C document's output block. It also checks that the
API tables above contain every name in `pyrmathparaxial.__all__`.

<!-- expected output of python/examples/example.py -->
```text
system_matrix: 0 0.5 -2 0
rayleigh_range: 4.9630215696521223
cavity_waist: 0.00029537738183635283 0.25
cardinal_points: 0.019999666666666666 49.999166652777546
rayleigh_range_f32: 4.96302223
thin_lens error: 257 1 1 invalid_input focal_length
```
