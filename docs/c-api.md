# C library

`capi/` is a thin, stateless layer over the Rust crate: it adds no formula and each
successful result has the bits of the corresponding Rust result. It exposes 49 functions in f64 (`double`) and f32 (`float`). Nothing is published.
Only the C boundary uses `unsafe`; the core Rust crate forbids unsafe code.

## Build and link

From the repository root, build the static and shared host libraries:

```sh
cargo build --release -p ricemath-paraxial-capi
```

For a no_std static library, with the Rust target installed:

```sh
cargo rustc --release -p ricemath-paraxial-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_paraxial_capi.a`;
link it using the microcontroller application's linker configuration.

On Linux, include `ricemath_paraxial.h` in `prog.c` and link the host static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_paraxial_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The header `capi/include/ricemath_paraxial.h` is generated from the C boundary:

```sh
python3 -I tools/gen_capi.py
```

The gate checks it with `python3 -I tools/gen_capi.py --check`, and compiles it as
C and C++. Include the generated header rather than declaring functions yourself.

## Names, types and conventions

The f64 name is `rm_paraxial_<function>`; append `_f32` for f32. Arguments follow
the Rust function's order. A struct input is a `const` pointer; a slice is a
pointer followed by a `size_t` length. Result pointers follow the inputs, and
`rm_paraxial_error_detail *detail` is always the last argument. The three helpers
`rm_paraxial_error_kind`, `rm_paraxial_error_kind_name` and `rm_paraxial_version`
have no detail argument. Every computation returns an `int32_t` status code.

Choose one length unit throughout, including vacuum wavelengths; angles are in
radians and indices are dimensionless. Light travels along increasing z. A ray's
slope is the slope in the medium, rather than the reduced slope n u, so the
matrix determinant across indices n1 to n2 is n1/n2. Curvature is 1/R, zero for a
flat surface, positive when a refracting surface's centre lies after it, and
positive for a concave mirror. Mirrors are unfolded. These are the conventions
of [PLAN.md C2](../PLAN.md#design-points).

The following C structs contain fields in the listed order. All fields are
`double`; their `_f32` counterparts have the same fields in `float`.

| Struct (prefix `rm_paraxial_`) | Fields and meaning |
|---|---|
| `ray_matrix` | `a`: height per height; `b`: height per slope (length); `c`: slope per height (inverse length); `d`: slope per slope. |
| `ray` | `height` (length), `slope` (dimensionless). |
| `complex` | `re`, `im`: real and imaginary components; q = z + i zR has length units. |
| `waist` | `radius` (length), `position` relative to the reference plane (length), negative before that plane. |
| `image` | `distance` (length), negative for a virtual image; `magnification` (dimensionless transverse magnification). |
| `cardinal_points_result` | `power` (inverse length); `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`, `front_nodal_point`, `back_nodal_point` (length). Front points are measured from the input plane, back points from the output plane; positive along light travel. |
| `seidel_sums` | `spherical`, `coma`, `astigmatism`, `petzval` (curvature of field), `distortion`: surface sums, each in length units. |

`system_seidel` takes three scalar array pointers, each followed by its `size_t` length.
All pointers must be non-null, including empty arrays. Indices contain one more entry
than curvatures; gaps contain one fewer (zero for an empty system). No surface cap applies.
Each array byte length must fit `isize::MAX`; an oversized length reports invalid input
at its length argument before any array is read. An empty system returns zero sums.

`RM_PARAXIAL_MAX_ELEMENTS` is 64: a system matrix slice must have at most 64 matrices.
Elements appear in the order encountered by light; an empty slice returns the
identity, but still requires a non-null pointer. No allocation is performed.

## Functions

In this table, names omit `rm_paraxial_`. Scalar inputs and results are `double`,
struct inputs are `const rm_paraxial_<type> *`, and each result is written through
a pointer. For f32, append `_f32` to function and struct names and use `float`.
Every row also takes the final optional `detail` pointer.

| Module | Function | Inputs in order | Result |
|---|---|---|---|
| gaussian | `rayleigh_range_m2` | `waist_radius`, `wavelength`, `index`, `m2` | scalar |
| gaussian | `divergence_half_angle_m2` | `waist_radius`, `wavelength`, `index`, `m2` | scalar (radians) |
| gaussian | `gouy_phase_hermite_gauss` | `rayleigh_range`, `z`, `m`: uint32_t, `n`: uint32_t | scalar (radians) |
| gaussian | `gouy_phase_laguerre_gauss` | `rayleigh_range`, `z`, `p`: uint32_t, `l`: int32_t | scalar (radians) |
| lens | `achromat_powers` | `power`, `abbe_1`, `abbe_2` | scalars `out_power_1`, `out_power_2` (inverse length) |
| matrix | `matrix_power` | `m`: ray_matrix, `n`: uint32_t | `ray_matrix` |
| seidel | `system_seidel` | `curvatures`, `curvatures_len`, `indices`, `indices_len`, `gaps`, `gaps_len`, `marginal`: ray, `chief`: ray | `seidel_sums` |
| beam | `mode_overlap` | `q1`: complex, `q2`: complex | scalar (power coupling) |
| beam | `mode_matching_distances` | `waist_in`, `waist_out`, `focal_length`, `wavelength`, `index` | scalars `out_distance_in` (waist to lens), `out_distance_out` (lens to waist) |
| cardinal | `system_image` | `m`: ray_matrix, `object_distance` | `image` |
| cardinal | `matrix_from_cardinal` | `power`, `front_principal_point`, `back_principal_point`, `index_in`, `index_out` | `ray_matrix` |
| cavity | `round_trip_stability` | `m`: ray_matrix | scalar (stable half trace; determinant one required) |
| cavity | `round_trip_q` | `m`: ray_matrix | `complex` (determinant one required) |
| cavity | `round_trip_gouy` | `m`: ray_matrix | scalar (radians; determinant one required) |
| matrix | `propagation` | `distance` | `ray_matrix` |
| matrix | `thin_lens` | `focal_length` | `ray_matrix` |
| matrix | `curved_mirror` | `curvature` | `ray_matrix` |
| matrix | `curved_interface` | `curvature`, `index_before`, `index_after` | `ray_matrix` |
| matrix | `compose` | `second`: ray_matrix, `first`: ray_matrix | `ray_matrix` (second times first) |
| matrix | `system_matrix` | `elements`: const ray_matrix pointer, `elements_len`: size_t | `ray_matrix` |
| matrix | `trace_ray` | `m`: ray_matrix, `ray`: ray | `ray` |
| matrix | `determinant` | `m`: ray_matrix | scalar |
| gaussian | `rayleigh_range` | `waist_radius`, `wavelength`, `index` | scalar |
| gaussian | `beam_radius` | `waist_radius`, `rayleigh_range`, `z` | scalar |
| gaussian | `wavefront_curvature` | `rayleigh_range`, `z` | scalar (inverse length) |
| gaussian | `gouy_phase` | `rayleigh_range`, `z` | scalar (radians) |
| gaussian | `divergence_half_angle` | `waist_radius`, `wavelength`, `index` | scalar (radians) |
| gaussian | `waist_from_beam` | `beam_radius`, `curvature`, `wavelength`, `index` | `waist` |
| beam | `transform_q` | `m`: ray_matrix, `q`: complex | `complex` |
| beam | `waist_after_system` | `m`: ray_matrix, `waist`: waist, `wavelength`, `index_in`, `index_out` | `waist` |
| cavity | `g_parameter` | `length`, `curvature` | scalar |
| cavity | `cavity_waist` | `length`, `curvature_1`, `curvature_2`, `wavelength` | `waist` |
| cavity | `mirror_spot_radii` | `length`, `curvature_1`, `curvature_2`, `wavelength` | scalars `out_mirror_1`, `out_mirror_2` |
| cavity | `gouy_phase_one_pass` | `length`, `curvature_1`, `curvature_2` | scalar (radians) |
| lens | `thick_lens_matrix` | `curvature_1`, `curvature_2`, `thickness`, `lens_index`, `medium_index` | `ray_matrix` |
| lens | `thick_lens_focal_length` | `curvature_1`, `curvature_2`, `thickness`, `lens_index`, `medium_index` | scalar |
| lens | `thin_lens_image` | `focal_length`, `object_distance` | `image` |
| cardinal | `cardinal_points` | `m`: ray_matrix, `index_in`, `index_out` | `cardinal_points_result` |
| seidel | `surface_seidel` | `curvature`, `index_before`, `index_after`, `marginal`: ray, `chief`: ray | `seidel_sums` |

Cavity functions assume index 1; use vacuum wavelength divided by index for a
cavity in another medium. See the Rust [specifications](../spec/) for domains and
validation bounds; the C layer applies the same checks and methods.

## Status codes

Success is `RM_PARAXIAL_OK` (0). An error is encoded as
`kind + 256 * (position + 1)`, where `position` is the zero-based C argument
position. If no argument can be identified, the code is just `kind`.
Thus `code >> 8` gives the position plus one, or zero when absent.

| Kind | Constant | Name / meaning |
|---|---|---|
| 0 | `RM_PARAXIAL_OK` | `ok`: success |
| 1 | `RM_PARAXIAL_INVALID_INPUT` | `invalid_input`: invalid numeric or structured input, or slice too long |
| 2 | `RM_PARAXIAL_NO_VALUE` | `no_value`: valid inputs have no finite result |
| 3 | `RM_PARAXIAL_NULL_POINTER` | `null_pointer`: required pointer is null |
| 4 | `RM_PARAXIAL_PANIC` | `panic`: internal panic caught with std |
| 5 | `RM_PARAXIAL_UNKNOWN_ERROR` | `unknown_error`: unrecognized core error variant |

`rm_paraxial_error_kind(code)` returns the low byte (`code & 255`).
`rm_paraxial_error_kind_name(code)` accepts the full code and returns a static,
NUL-terminated name from the table, or `unknown` for another kind.
`rm_paraxial_version(void)` returns the core version as a static NUL-terminated
string. Do not free or modify either returned string.

## Error details

`rm_paraxial_error_detail` is shared by f64 and f32 calls. Its size is 208 bytes,
with the following byte offsets and field types:

| Offset | Field | Type / meaning |
|---|---|---|
| 0 | `code` | `int32_t`: the returned status code |
| 4 | `set` | `uint32_t`: bits indicating valid numeric fields |
| 8 | `expected` | `uint64_t`: expected integer |
| 16 | `found` | `uint64_t`: found integer |
| 24 | `index` | `uint64_t`: index |
| 32 | `expected_value` | `double`: expected floating value |
| 40 | `found_value` | `double`: found floating value |
| 48 | `field` | `char[32]`: core field name |
| 80 | `reason` | `char[128]`: explanation |

The `set` bits are `RM_PARAXIAL_DETAIL_EXPECTED` (1),
`RM_PARAXIAL_DETAIL_FOUND` (2), `RM_PARAXIAL_DETAIL_INDEX` (4),
`RM_PARAXIAL_DETAIL_EXPECTED_VALUE` (8), and `RM_PARAXIAL_DETAIL_FOUND_VALUE` (16).
Numeric fields without a set bit are zero. Core errors supply no numbers.
Only the length limit of `rm_paraxial_system_matrix` (including `_f32`) supplies
`expected` (64) and `found` (the supplied length), setting both bits.

`field` preserves the core name; the status code identifies the C argument.
For example, the core field `elements` maps to the C slice pointer argument,
while a C length-limit error has field `elements_len`. Errors without a field
use an empty string. `field` and `reason` contain UTF-8, truncated at a character
boundary to fit and always NUL-terminated; unused bytes are zero.

Passing `NULL` for `detail` is allowed. Otherwise the library writes the whole
struct once on every outcome, after panic handling and any successful result
writes. On success every field is zero. It needs no initialization. Use one
caller-owned struct for each call in progress; it must not overlap any other
argument, including inputs or result pointers. Overlap is not checked.

## Outputs, pointers, panics and threads

Value outputs are written only on success; on error they retain their previous
contents. All required pointer arguments are checked for null before conversions
and core validation, in argument order. Null gives kind 3 even for an empty
slice. Other invalid pointers cannot be diagnosed: non-null inputs must be
aligned, initialized and readable for their declared types and lengths; outputs
must be aligned and writable. Struct and slice inputs may overlap a value output
because they are copied before results are written. Keep the two mirror spot
outputs separate to retain both results.

With `std`, core panics are caught and return kind 4. Without `std`, panics are
not caught; the static library's panic handler spins. Normal input errors return
status codes in either mode.

There is no stored error state, global mutable state, or allocation. Calls may
run concurrently on any thread. Callers must synchronize access to shared
writable memory and give each call in progress its own detail struct. Error
strings returned by the helpers are immutable and may be shared.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
The gate builds and runs it against both host libraries and compares their
outputs with the block below.

<!-- expected output of capi/examples/example.c -->
```text
system_matrix: 0 0.5 -2 0
rayleigh_range: 4.9630215696521223
cavity_waist: 0.00029537738183635283 0.25
cardinal_points: 0.019999666666666666 49.999166652777546
rayleigh_range_f32: 4.96302223
thin_lens error: 257 1 1 invalid_input focal_length
```
