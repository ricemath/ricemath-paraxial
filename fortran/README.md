# ricemath-paraxial for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

The module `ricemath_paraxial` calls the C library of `ricemath-paraxial` through `iso_c_binding`.
Build and test it with `bash fortran/check.sh` after `cargo build --release -p ricemath-paraxial-capi`.

## Example

This complete program calls three functions and shows how one error is read. Copy it to
`paraxial_example.f90`.

```fortran
program paraxial_example
  use, intrinsic :: iso_c_binding
  use ricemath_paraxial
  implicit none
  real(c_double) :: zr, w, phi
  integer(c_int32_t) :: status
  type(rm_paraxial_error_detail) :: detail
  call rayleigh_range(1.0e-3_c_double, 1.0e-6_c_double, 1.0_c_double, zr, status)
  write (*, '(a, f10.4)') 'Rayleigh range (m): ', zr
  call beam_radius(1.0e-3_c_double, zr, 1.0_c_double, w, status)
  write (*, '(a, f10.6)') 'Beam radius at 1 m (m): ', w
  call gouy_phase(zr, 1.0_c_double, phi, status)
  write (*, '(a, f10.6)') 'Gouy phase at 1 m (rad): ', phi
  call rayleigh_range(0.0_c_double, 1.0e-6_c_double, 1.0_c_double, zr, status, detail)
  if (status /= 0) then
    write (*, '(a, i0, a, a)') 'Error ', status, ': ', error_kind_name(status)
    write (*, '(a, a)') 'Reason: ', detail_reason(detail)
  end if
end program paraxial_example
```

The output of this program is:

```text
Rayleigh range (m):     3.1416
Beam radius at 1 m (m):   0.001049
Gouy phase at 1 m (rad):   0.308169
Error 257: invalid_input
Reason: must be greater than 0
```

Compile and run it with the module file `ricemath_paraxial.f90` from `fortran/src/` and the C library
built by `cargo build --release -p ricemath-paraxial-capi` (in `target/release/`):

```sh
gfortran -std=f2018 fortran/src/ricemath_paraxial.f90 paraxial_example.f90 \
  -Ltarget/release -lricemath_paraxial_capi -o paraxial_example
LD_LIBRARY_PATH=target/release ./paraxial_example
```

## Plain calls

Each procedure gives an `out` value, a `status` (0 is success) and an optional `detail`.

```fortran
use ricemath_paraxial
real(c_double) :: zr
integer(c_int32_t) :: status
call rayleigh_range(0.001_c_double, 1.0e-6_c_double, 1.0_c_double, zr, status)
```

`zr` is the Rayleigh range in metres. `beam_radius`, `wavefront_curvature` and `gouy_phase` are
called the same way.

## Numbers with an uncertainty

This section is for users who want an uncertainty in each input. You can ignore it.
Plain calls do not change: same names, same signatures, same results, same error text.

The module `ricemath_paraxial_uncertain` gives `rayleigh_range`, `beam_radius`,
`wavefront_curvature` and `gouy_phase` a second form under the same name. It takes one
`measured(value, std_dev)` for each input, in the order of the plain procedure, and gives a
`measured_result`. Using this module, the plain call still works as before.

```fortran
use ricemath_paraxial_uncertain
real(c_double) :: zr
type(measured_result) :: r
integer(c_int32_t) :: status
! Plain call.
call rayleigh_range(0.001_c_double, 1.0e-6_c_double, 1.0_c_double, zr, status)
! Uncertain call: r%value has the same bits as zr.
call rayleigh_range(measured(0.001_c_double, 1.0e-5_c_double), &
                    measured(1.0e-6_c_double, 1.0e-8_c_double), &
                    measured(1.0_c_double, 0.0_c_double), r, status)
! r%std_dev is the standard deviation; r%gradient has one partial derivative for each input.
```

`std_dev` follows `sum(g(i) g(j) u(i) u(j) r(i,j))`: `g` is the gradient, `u` the standard
deviations and `r` the correlation matrix. Give `r` as the optional argument `corr` (a square
array, 1 on the diagonal); with no `corr` the inputs are independent. A `std_dev` of 0 is an exact
input. A negative, infinite or NaN `std_dev`, or a nominal value outside its range, gives a
nonzero `status`; `detail_reason` and `detail_field` name the reason (`std_dev` for a bad `std_dev`).

## More functions with an uncertainty

The module `ricemath_paraxial_uncertain_forms` gives each other function that has a `_propagate` form in
the C library (43 functions, for example `thin_lens`, `compose`, `cardinal_points`, `abbe_number`,
`surface_seidel`, `round_trip_q`) a second form under the plain name. Use it with
`use ricemath_paraxial_uncertain_forms`. The module is generated: run `python3 fortran/gen/gen_uncertain.py`.

- Each real input is a `measured`. A matrix input is a `measured_matrix` (`a`, `b`, `c`, `d`), a ray is a
  `measured_ray` (`height`, `slope`), a complex number is a `measured_complex` (`re`, `im`), a waist is a
  `measured_waist` (`radius`, `position`) and the Seidel sums are a `measured_sums`. An integer input
  (the mode orders, the power `n`) is a plain `integer(c_int32_t)`, after the real inputs.
- A function with one result gives a `measured_result`. A function with a record result gives an array of
  `measured_result`, one for each field of the C record in its order: the ray matrix `a b c d`, a ray `height
  slope`, a complex number `re im`, a waist `radius position`, an image `distance magnification`, the
  Seidel sums `spherical coma astigmatism petzval distortion`, and the cardinal points `power`,
  `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`,
  `front_nodal_point`, `back_nodal_point`. `achromat_powers`, `mirror_spot_radii` and
  `mode_matching_distances` give two `measured_result` arguments.
- The arguments after the inputs are the same as in `rayleigh_range`: `status`, the optional `detail`
  and the optional `corr`. An invalid input gives a nonzero `status`.

```fortran
use ricemath_paraxial_uncertain_forms
type(measured_result) :: r(4)
call thin_lens(measured(0.1_c_double, 0.001_c_double), r, status)
```

`fortran/test/check_uncertain_forms.f90` replays the reference rows of the test data folders
through these calls with exact inputs, and gives one negative `std_dev` to each function.
`tests/fortran_uncertain_coverage.rs` reads the C header and fails with the name of a function that is not here.
The mode orders must fit in 32 bits with a sign, as in the plain procedures.

## How to read the note

`r%note` explains a result. `note_text(r%note)` is empty for no note, or
`near_limit: <input name>` when the nominal value plus or minus 2 standard deviations leaves the
range of that input, or `unavailable: <reason>` for an output with no value. A `near_limit` call
has `status` 0 and the full result; it is never silent.

Plain calls do not change.

## Mode functions

The module has five mode functions, each as a subroutine with a `status` argument, in double form and `_f32` form:
`hermite_gauss_amplitude`, `hermite_gauss_intensity`, `laguerre_gauss_amplitude`,
`laguerre_gauss_intensity` and `elliptical_gauss_amplitude`. An amplitude returns two numbers in
`out` (type `rm_paraxial_complex`): the real part `out%re` and the imaginary part `out%im`. An intensity returns one number.
`fortran/test/check_modes.f90` replays rows of `tests/data/modes.tsv`.

## Functions

Each function below is a subroutine of the module `ricemath_paraxial`, in the order of the reference page.

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Fortran call:** `call propagation(distance, out, status, detail)`. The single-precision form is `propagation_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: distance
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.

**Result:** A ray matrix.

**It fails when:** `distance` is NaN (not a number) or infinite.

### `thin_lens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Fortran call:** `call thin_lens(focal_length, out, status, detail)`. The single-precision form is `thin_lens_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: focal_length
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `focal_length`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.

**Result:** A ray matrix.

**It fails when:** `focal_length` is 0, NaN or infinite.

**Example:** a thin lens with a focal length of 0.1 metres. Entry C is minus one divided by the focal length.

```fortran
use ricemath_paraxial
type(rm_paraxial_ray_matrix) :: m
integer(c_int32_t) :: status
call thin_lens(0.1_c_double, m, status)
print *, status, m%a, m%b, m%c, m%d
! Output: 0  1.0  0.0  -10.0  1.0
```

### `curved_mirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Fortran call:** `call curved_mirror(curvature, out, status, detail)`. The single-precision form is `curved_mirror_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: curvature
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.

**Result:** A ray matrix.

**It fails when:** `curvature` is NaN or infinite.

### `curved_interface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Fortran call:** `call curved_interface(curvature, index_before, index_after, out, status, detail)`. The single-precision form is `curved_interface_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: curvature
real(c_double), intent(in) :: index_before
real(c_double), intent(in) :: index_after
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `index_before`: refractive index in front of the surface, above 0. `index_after`: refractive index behind the surface, above 0.

**Result:** A ray matrix.

**It fails when:** `curvature` is not finite, or an index is not finite or is not above 0.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Fortran call:** `call compose(second, first, out, status, detail)`. The single-precision form is `compose_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: second
type(rm_paraxial_ray_matrix), intent(in) :: first
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `grin_medium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Fortran call:** `call grin_medium(length, gradient, out, status, detail)`. The single-precision form is `grin_medium_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: length
real(c_double), intent(in) :: gradient
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite.

**Result:** A ray matrix.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `matrix_power`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Fortran call:** `call matrix_power(m, n, out, status, detail)`. The single-precision form is `matrix_power_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
integer(c_int32_t), intent(in) :: n
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more.

**Result:** A ray matrix.

**It fails when:** an element of `m` is not finite, or a product is too large for the number type.

### `system_matrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Fortran call:** `call system_matrix(elements, out, status, detail)`. The single-precision form is `system_matrix_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: elements(:)
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `elements`: a list of matrices in the order that the light meets them. Each element is finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or a product is too large for the number type.

### `trace_ray`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Fortran call:** `call trace_ray(m, ray, out, status, detail)`. The single-precision form is `trace_ray_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
type(rm_paraxial_ray), intent(in) :: ray
type(rm_paraxial_ray), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in <abbr title="Angle unit for which a half turn is pi.">[radians](https://en.wikipedia.org/wiki/Radian)</abbr>. Both are finite.

**Result:** A ray with the new height and slope.

**It fails when:** the matrix or the ray is not finite, or the result is too large for the number type.

### `real_refract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Fortran call:** `call real_refract(curvature, index_before, index_after, ray, out, status, detail)`. The single-precision form is `real_refract_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: curvature
real(c_double), intent(in) :: index_before
real(c_double), intent(in) :: index_after
type(rm_paraxial_ray), intent(in) :: ray
type(rm_paraxial_ray), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray after the surface.

**It fails when:** an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection).

### `real_transfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Fortran call:** `call real_transfer(distance, ray, out, status, detail)`. The single-precision form is `real_transfer_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: distance
type(rm_paraxial_ray), intent(in) :: ray
type(rm_paraxial_ray), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray at the end of the gap.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Fortran call:** `call determinant(m, out, status, detail)`. The single-precision form is `determinant_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: a matrix with finite elements.

**Result:** One number.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `rayleigh_range`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Fortran call:** `call rayleigh_range(waist_radius, wavelength, index, out, status, detail)`. The single-precision form is `rayleigh_range_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: waist_radius
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or the result is too large for the number type.

### `beam_radius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Fortran call:** `call beam_radius(waist_radius, rayleigh_range, z, out, status, detail)`. The single-precision form is `beam_radius_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: waist_radius
real(c_double), intent(in) :: rayleigh_range
real(c_double), intent(in) :: z
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `waist_radius`: radius at the waist, in your length unit. Finite and above 0. `rayleigh_range`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist.

**Result:** The beam radius at `z`, in your length unit.

**It fails when:** `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `wavefront_curvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Fortran call:** `call wavefront_curvature(rayleigh_range, z, out, status, detail)`. The single-precision form is `wavefront_curvature_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: rayleigh_range
real(c_double), intent(in) :: z
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### `gouy_phase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Fortran call:** `call gouy_phase(rayleigh_range, z, out, status, detail)`. The single-precision form is `gouy_phase_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: rayleigh_range
real(c_double), intent(in) :: z
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### `divergence_half_angle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Fortran call:** `call divergence_half_angle(waist_radius, wavelength, index, out, status, detail)`. The single-precision form is `divergence_half_angle_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: waist_radius
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0.

### `waist_from_beam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Fortran call:** `call waist_from_beam(beam_radius, curvature, wavelength, index, out, status, detail)`. The single-precision form is `waist_from_beam_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: beam_radius
real(c_double), intent(in) :: curvature
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
type(rm_paraxial_waist), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `beam_radius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** A waist: its radius and its distance from the measured place.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result is too large.

### `rayleigh_range_m2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Fortran call:** `call rayleigh_range_m2(waist_radius, wavelength, index, m2, out, status, detail)`. The single-precision form is `rayleigh_range_m2_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: waist_radius
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
real(c_double), intent(in) :: m2
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `divergence_half_angle_m2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Fortran call:** `call divergence_half_angle_m2(waist_radius, wavelength, index, m2, out, status, detail)`. The single-precision form is `divergence_half_angle_m2_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: waist_radius
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
real(c_double), intent(in) :: m2
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `gouy_phase_hermite_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Fortran call:** `call gouy_phase_hermite_gauss(rayleigh_range, z, m, n, out, status, detail)`. The single-precision form is `gouy_phase_hermite_gauss_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: rayleigh_range
real(c_double), intent(in) :: z
integer(c_int32_t), intent(in) :: m
integer(c_int32_t), intent(in) :: n
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `gouy_phase_laguerre_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Fortran call:** `call gouy_phase_laguerre_gauss(rayleigh_range, z, p, l, out, status, detail)`. The single-precision form is `gouy_phase_laguerre_gauss_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: rayleigh_range
real(c_double), intent(in) :: z
integer(c_int32_t), intent(in) :: p
integer(c_int32_t), intent(in) :: l
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `hermite_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**Fortran call:** `call hermite_gauss_amplitude(l, m, x, y, z, waist_radius, wavelength, index, out, status, detail)`. The single-precision form is `hermite_gauss_amplitude_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
integer(c_int32_t), intent(in) :: l
integer(c_int32_t), intent(in) :: m
real(c_double), intent(in) :: x
real(c_double), intent(in) :: y
real(c_double), intent(in) :: z
real(c_double), intent(in) :: waist_radius
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
type(rm_paraxial_complex), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `hermite_gauss_intensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**Fortran call:** `call hermite_gauss_intensity(l, m, x, y, z, waist_radius, wavelength, index, out, status, detail)`. The single-precision form is `hermite_gauss_intensity_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
integer(c_int32_t), intent(in) :: l
integer(c_int32_t), intent(in) :: m
real(c_double), intent(in) :: x
real(c_double), intent(in) :: y
real(c_double), intent(in) :: z
real(c_double), intent(in) :: waist_radius
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `laguerre_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**Fortran call:** `call laguerre_gauss_amplitude(p, l, r, phi, z, waist_radius, wavelength, index, out, status, detail)`. The single-precision form is `laguerre_gauss_amplitude_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
integer(c_int32_t), intent(in) :: p
integer(c_int32_t), intent(in) :: l
real(c_double), intent(in) :: r
real(c_double), intent(in) :: phi
real(c_double), intent(in) :: z
real(c_double), intent(in) :: waist_radius
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
type(rm_paraxial_complex), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `laguerre_gauss_intensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**Fortran call:** `call laguerre_gauss_intensity(p, l, r, phi, z, waist_radius, wavelength, index, out, status, detail)`. The single-precision form is `laguerre_gauss_intensity_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
integer(c_int32_t), intent(in) :: p
integer(c_int32_t), intent(in) :: l
real(c_double), intent(in) :: r
real(c_double), intent(in) :: phi
real(c_double), intent(in) :: z
real(c_double), intent(in) :: waist_radius
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `elliptical_gauss_amplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**Fortran call:** `call elliptical_gauss_amplitude(x, y, z, waist_x, waist_y, z0_x, z0_y, wavelength, index, out, status, detail)`. The single-precision form is `elliptical_gauss_amplitude_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: x
real(c_double), intent(in) :: y
real(c_double), intent(in) :: z
real(c_double), intent(in) :: waist_x
real(c_double), intent(in) :: waist_y
real(c_double), intent(in) :: z0_x
real(c_double), intent(in) :: z0_y
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
type(rm_paraxial_complex), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `x`, `y`: transverse offsets, finite. `z`: distance on the beam axis, finite. `waist_x`, `waist_y`: waist radii, above 0. `z0_x`, `z0_y`: focus positions, finite. `wavelength`, `index`: above 0 and finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `transform_q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Fortran call:** `call transform_q(m, q, out, status, detail)`. The single-precision form is `transform_q_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
type(rm_paraxial_complex), intent(in) :: q
type(rm_paraxial_complex), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.

**Result:** The q parameter after the system.

**It fails when:** an element of `m` or a part of `q` is not finite, or the result has no finite value.

### `waist_after_system`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Fortran call:** `call waist_after_system(m, waist, wavelength, index_in, index_out, out, status, detail)`. The single-precision form is `waist_after_system_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
type(rm_paraxial_waist), intent(in) :: waist
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index_in
real(c_double), intent(in) :: index_out
type(rm_paraxial_waist), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `index_in`: index before the system, above 0. `index_out`: index after the system, above 0.

**Result:** The new waist: its radius and its position.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result has no finite value.

### `mode_overlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Fortran call:** `call mode_overlap(q1, q2, out, status, detail)`. The single-precision form is `mode_overlap_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_complex), intent(in) :: q1
type(rm_paraxial_complex), intent(in) :: q2
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit.

**It fails when:** `q1` or `q2` is not valid, or the result is too large.

### `mode_matching_distances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Fortran call:** `call mode_matching_distances(waist_in, waist_out, focal_length, wavelength, index, out_distance_in, out_distance_out, status, detail)`. The single-precision form is `mode_matching_distances_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: waist_in
real(c_double), intent(in) :: waist_out
real(c_double), intent(in) :: focal_length
real(c_double), intent(in) :: wavelength
real(c_double), intent(in) :: index
real(c_double), intent(out) :: out_distance_in
real(c_double), intent(out) :: out_distance_out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `waist_in`: radius of the first waist, in your length unit. Above 0. `waist_out`: radius of the wanted waist, in the same unit. Above 0. `focal_length`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist.

**It fails when:** an input is not finite or is not above 0, or the focal length is too short for this pair of waists.

### `g_parameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Fortran call:** `call g_parameter(length, curvature, out, status, detail)`. The single-precision form is `g_parameter_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: length
real(c_double), intent(in) :: curvature
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature`: mirror curvature, in 1 per your length unit. Finite.

**Result:** The g number.

**It fails when:** `length` is not finite or not above 0, or `curvature` is not finite.

### `cavity_waist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Fortran call:** `call cavity_waist(length, curvature_1, curvature_2, wavelength, out, status, detail)`. The single-precision form is `cavity_waist_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: length
real(c_double), intent(in) :: curvature_1
real(c_double), intent(in) :: curvature_2
real(c_double), intent(in) :: wavelength
type(rm_paraxial_waist), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** A waist: its radius and its distance from the first mirror.

**It fails when:** an input is not valid, or the cavity is not stable and has no steady beam.

### `mirror_spot_radii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Fortran call:** `call mirror_spot_radii(length, curvature_1, curvature_2, wavelength, out_mirror_1, out_mirror_2, status, detail)`. The single-precision form is `mirror_spot_radii_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: length
real(c_double), intent(in) :: curvature_1
real(c_double), intent(in) :: curvature_2
real(c_double), intent(in) :: wavelength
real(c_double), intent(out) :: out_mirror_1
real(c_double), intent(out) :: out_mirror_2
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** Two radii: on the first mirror and on the second mirror.

**It fails when:** an input is not valid, or the cavity is not stable.

### `gouy_phase_one_pass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Fortran call:** `call gouy_phase_one_pass(length, curvature_1, curvature_2, out, status, detail)`. The single-precision form is `gouy_phase_one_pass_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: length
real(c_double), intent(in) :: curvature_1
real(c_double), intent(in) :: curvature_2
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite.

**Result:** The phase, in radians.

**It fails when:** an input is not valid, or the cavity is not stable.

### `round_trip_stability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Fortran call:** `call round_trip_stability(m, out, status, detail)`. The single-precision form is `round_trip_stability_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** A number. The cavity is stable when its size is below 1.

**It fails when:** an element of `m` is not finite, or the result is too large.

### `round_trip_q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Fortran call:** `call round_trip_q(m, out, status, detail)`. The single-precision form is `round_trip_q_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
type(rm_paraxial_complex), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The q parameter of the repeating beam, a complex number.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `round_trip_gouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Fortran call:** `call round_trip_gouy(m, out, status, detail)`. The single-precision form is `round_trip_gouy_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The phase, in radians.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `thick_lens_matrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Fortran call:** `call thick_lens_matrix(curvature_1, curvature_2, thickness, lens_index, medium_index, out, status, detail)`. The single-precision form is `thick_lens_matrix_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: curvature_1
real(c_double), intent(in) :: curvature_2
real(c_double), intent(in) :: thickness
real(c_double), intent(in) :: lens_index
real(c_double), intent(in) :: medium_index
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, or an element of the result is too large.

### `thick_lens_focal_length`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Fortran call:** `call thick_lens_focal_length(curvature_1, curvature_2, thickness, lens_index, medium_index, out, status, detail)`. The single-precision form is `thick_lens_focal_length_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: curvature_1
real(c_double), intent(in) :: curvature_2
real(c_double), intent(in) :: thickness
real(c_double), intent(in) :: lens_index
real(c_double), intent(in) :: medium_index
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** The focal length, in your length unit.

**It fails when:** an input is not valid, or the lens has no power (it is <abbr title="A system with zero focusing power and no finite axial focal points.">[afocal](https://en.wikipedia.org/wiki/Afocal_system)</abbr>) so the focal length is infinite.

### `thin_lens_image`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Fortran call:** `call thin_lens_image(focal_length, object_distance, out, status, detail)`. The single-precision form is `thin_lens_image_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: focal_length
real(c_double), intent(in) :: object_distance
type(rm_paraxial_image), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `object_distance`: distance from the object to the lens, in the same unit. Finite.

**Result:** An image: its distance behind the lens and its magnification.

**It fails when:** an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity.

### `abbe_number`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Fortran call:** `call abbe_number(index_d, index_f, index_c, out, status, detail)`. The single-precision form is `abbe_number_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: index_d
real(c_double), intent(in) :: index_f
real(c_double), intent(in) :: index_c
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `index_d`: index at the yellow d line. Finite and above 0. `index_f`: index at the blue F line. Finite and above 0. `index_c`: index at the red C line. Finite and above 0, and not equal to `index_f`.

**Result:** The Abbe number. A high number means little colour spread.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### `partial_dispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Fortran call:** `call partial_dispersion(index_short, index_long, index_f, index_c, out, status, detail)`. The single-precision form is `partial_dispersion_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: index_short
real(c_double), intent(in) :: index_long
real(c_double), intent(in) :: index_f
real(c_double), intent(in) :: index_c
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `index_short`: index at the shorter wavelength. Finite and above 0. `index_long`: index at the longer wavelength. Finite and above 0. `index_f`: index at the F line. Finite and above 0. `index_c`: index at the C line. Finite and above 0, and not equal to `index_f`.

**Result:** The partial dispersion, a number without a unit.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### `axial_colour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Fortran call:** `call axial_colour(focal_length, abbe, out, status, detail)`. The single-precision form is `axial_colour_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: focal_length
real(c_double), intent(in) :: abbe
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0.

**Result:** The focus shift, in your length unit.

**It fails when:** an input is not finite or is 0, or the result is not finite.

### `achromat_powers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Fortran call:** `call achromat_powers(power, abbe_1, abbe_2, out_power_1, out_power_2, status, detail)`. The single-precision form is `achromat_powers_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: power
real(c_double), intent(in) :: abbe_1
real(c_double), intent(in) :: abbe_2
real(c_double), intent(out) :: out_power_1
real(c_double), intent(out) :: out_power_2
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe_1`: Abbe number of the first glass. Finite and not 0. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** Two powers: one for each lens.

**It fails when:** an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite.

### `secondary_spectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Fortran call:** `call secondary_spectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2, out, status, detail)`. The single-precision form is `secondary_spectrum_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: focal_length
real(c_double), intent(in) :: partial_1
real(c_double), intent(in) :: abbe_1
real(c_double), intent(in) :: partial_2
real(c_double), intent(in) :: abbe_2
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `focal_length`: focal length of the pair, in your length unit. Finite and not 0. `partial_1`: partial dispersion of the first glass. Finite. `abbe_1`: Abbe number of the first glass. Finite and not 0. `partial_2`: partial dispersion of the second glass. Finite. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** The focus shift that stays, in your length unit.

**It fails when:** an input is not valid, the two Abbe numbers are equal, or the result is not finite.

### `cardinal_points`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Fortran call:** `call cardinal_points(m, index_in, index_out, out, status, detail)`. The single-precision form is `cardinal_points_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
real(c_double), intent(in) :: index_in
real(c_double), intent(in) :: index_out
type(rm_paraxial_cardinal_points_result), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: the system matrix. All elements are finite. `index_in`: index in front of the system. Finite and above 0. `index_out`: index behind the system. Finite and above 0.

**Result:** The power and the places of the focal, principal and <abbr title="A ray directed toward the first leaves the second at the same angle.">[nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics))</abbr>.

**It fails when:** an input is not valid, or the system has no power (an afocal system has no finite points).

### `system_image`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Fortran call:** `call system_image(m, object_distance, out, status, detail)`. The single-precision form is `system_image_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_ray_matrix), intent(in) :: m
real(c_double), intent(in) :: object_distance
type(rm_paraxial_image), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `m`: the system matrix, from the object plane to the image plane. All elements are finite. `object_distance`: distance from the front of the system to the object, in your length unit. Finite.

**Result:** An image: its distance and its magnification.

**It fails when:** an input is not finite, or the image is at infinity.

### `matrix_from_cardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Fortran call:** `call matrix_from_cardinal(power, front_principal_point, back_principal_point, index_in, index_out, out, status, detail)`. The single-precision form is `matrix_from_cardinal_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: power
real(c_double), intent(in) :: front_principal_point
real(c_double), intent(in) :: back_principal_point
real(c_double), intent(in) :: index_in
real(c_double), intent(in) :: index_out
type(rm_paraxial_ray_matrix), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `power`: the power of the system, in 1 per your length unit. Finite and not 0. `front_principal_point`: place of the front principal point, in your length unit. Finite. `back_principal_point`: place of the back principal point, in the same unit. Finite. `index_in`: index in front. Finite and above 0. `index_out`: index behind. Finite and above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, the power is 0, or a result is not finite.

### `surface_seidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Fortran call:** `call surface_seidel(curvature, index_before, index_after, marginal, chief, out, status, detail)`. The single-precision form is `surface_seidel_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: curvature
real(c_double), intent(in) :: index_before
real(c_double), intent(in) :: index_after
type(rm_paraxial_ray), intent(in) :: marginal
type(rm_paraxial_ray), intent(in) :: chief
type(rm_paraxial_seidel_sums), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `curvature`: curvature of the surface, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite.

**Result:** The five Seidel sums for the surface.

**It fails when:** an input is not finite, an index is not above 0, or a sum is not finite.

### `system_seidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Fortran call:** `call system_seidel(curvatures, indices, gaps, marginal, chief, out, status, detail)`. The single-precision form is `system_seidel_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: curvatures(:)
real(c_double), intent(in) :: indices(:)
real(c_double), intent(in) :: gaps(:)
type(rm_paraxial_ray), intent(in) :: marginal
type(rm_paraxial_ray), intent(in) :: chief
type(rm_paraxial_seidel_sums), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface.

**Result:** The five Seidel sums for the whole system.

**It fails when:** the lists have lengths that do not fit, an input is not valid, or a sum is not finite.

### `stop_shift_seidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Fortran call:** `call stop_shift_seidel(sums, e, out, status, detail)`. The single-precision form is `stop_shift_seidel_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
type(rm_paraxial_seidel_sums), intent(in) :: sums
real(c_double), intent(in) :: e
type(rm_paraxial_seidel_sums), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite.

**Result:** The five Seidel sums for the new stop place.

**It fails when:** an input is not finite, or a result is not finite.

### `thin_lens_seidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Fortran call:** `call thin_lens_seidel(power, lens_index, shape, position, height, lagrange, out, status, detail)`. The single-precision form is `thin_lens_seidel_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: power
real(c_double), intent(in) :: lens_index
real(c_double), intent(in) :: shape
real(c_double), intent(in) :: position
real(c_double), intent(in) :: height
real(c_double), intent(in) :: lagrange
type(rm_paraxial_seidel_sums), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lens_index`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite.

**Result:** The five Seidel sums for the lens.

**It fails when:** an input is not valid, or a sum is not finite.

### `best_form_shape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Fortran call:** `call best_form_shape(lens_index, position, out, status, detail)`. The single-precision form is `best_form_shape_f32` with `real(c_float)` in place of `real(c_double)`. `status` is 0 on success. `detail` is optional.

**Types:**

```fortran
real(c_double), intent(in) :: lens_index
real(c_double), intent(in) :: position
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
type(rm_paraxial_error_detail), intent(out), optional :: detail
```

**Inputs:** `lens_index`: index of the glass. Finite and above 1. `position`: the object position factor. Finite.

**Result:** The shape factor of the best lens.

**It fails when:** an input is not finite, `lens_index` is not above 1, or the result is not finite.

The batch functions are in the Rust library only. The uncertain forms (`_u` and `_propagate`) are not separate subroutines: they are the second form under the plain name (see "More functions with an uncertainty").

Not in this language: `rayleigh_range_batch`, `divergence_half_angle_batch`, `batch_kernel`, `waist_after_system_u`, `waist_after_system_propagate`, `mode_matching_distances_u`, `mode_matching_distances_propagate`, `system_image_u`, `system_image_propagate`, `cardinal_points_u`, `cardinal_points_propagate`, `matrix_from_cardinal_u`, `matrix_from_cardinal_propagate`, `g_parameter_u`, `g_parameter_propagate`, `gouy_phase_one_pass_u`, `gouy_phase_one_pass_propagate`, `cavity_waist_u`, `cavity_waist_propagate`, `mirror_spot_radii_u`, `mirror_spot_radii_propagate`, `rayleigh_range_u`, `rayleigh_range_propagate`, `beam_radius_u`, `beam_radius_propagate`, `wavefront_curvature_u`, `wavefront_curvature_propagate`, `gouy_phase_u`, `gouy_phase_propagate`, `divergence_half_angle_u`, `divergence_half_angle_propagate`, `waist_from_beam_u`, `waist_from_beam_propagate`, `rayleigh_range_m2_u`, `rayleigh_range_m2_propagate`, `divergence_half_angle_m2_u`, `divergence_half_angle_m2_propagate`, `gouy_phase_hermite_gauss_u`, `gouy_phase_hermite_gauss_propagate`, `gouy_phase_laguerre_gauss_u`, `gouy_phase_laguerre_gauss_propagate`, `thick_lens_matrix_u`, `thick_lens_matrix_propagate`, `thick_lens_focal_length_u`, `thick_lens_focal_length_propagate`, `thin_lens_image_u`, `thin_lens_image_propagate`, `abbe_number_u`, `abbe_number_propagate`, `partial_dispersion_u`, `partial_dispersion_propagate`, `axial_colour_u`, `axial_colour_propagate`, `achromat_powers_u`, `achromat_powers_propagate`, `secondary_spectrum_u`, `secondary_spectrum_propagate`, `compose_u`, `compose_propagate`, `determinant_u`, `determinant_propagate`, `trace_ray_u`, `trace_ray_propagate`, `matrix_power_u`, `matrix_power_propagate`, `propagation_u`, `propagation_propagate`, `thin_lens_u`, `thin_lens_propagate`, `curved_mirror_u`, `curved_mirror_propagate`, `curved_interface_u`, `curved_interface_propagate`, `grin_medium_u`, `grin_medium_propagate`, `real_transfer_u`, `real_transfer_propagate`, `real_refract_u`, `real_refract_propagate`, `transform_q_u`, `transform_q_propagate`, `mode_overlap_u`, `mode_overlap_propagate`, `round_trip_q_u`, `round_trip_q_propagate`, `round_trip_gouy_u`, `round_trip_gouy_propagate`, `round_trip_stability_u`, `round_trip_stability_propagate`, `surface_seidel_u`, `surface_seidel_propagate`, `stop_shift_seidel_u`, `stop_shift_seidel_propagate`, `thin_lens_seidel_u`, `thin_lens_seidel_propagate`, `best_form_shape_u`, `best_form_shape_propagate`.

## Release notes

The newest entry is first.

- **0.1.1 (2026-12-12), repository:** the Fortran module `ricemath_paraxial` is in the repository. It calls the C library through `iso_c_binding`.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
