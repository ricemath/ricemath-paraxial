# ricemath-paraxial for Fortran

The module `ricemath_paraxial` calls the C library of `ricemath-paraxial` through `iso_c_binding`.
Build and test it with `bash fortran/check.sh` after `cargo build --release -p ricemath-paraxial-capi`.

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

`fortran/test/check_uncertain_forms.f90` replays the reference rows of `tests/fixtures` and `tests/data`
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
