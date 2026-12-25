# Mode amplitudes (Rust, module `modes`)

Later language tasks read the signatures here. Fields are returned as `(re, im)` (no complex type).
`T` is `f32` or `f64`; the inner calculation is `f64` with `libm`.

```rust
pub fn hermite_gauss_amplitude<T: Float>(l: u32, m: u32, x: T, y: T, z: T, waist_radius: T, wavelength: T, index: T) -> Result<(T, T), Error>
pub fn hermite_gauss_intensity<T: Float>(l: u32, m: u32, x: T, y: T, z: T, waist_radius: T, wavelength: T, index: T) -> Result<T, Error>
pub fn laguerre_gauss_amplitude<T: Float>(p: u32, l: i32, r: T, phi: T, z: T, waist_radius: T, wavelength: T, index: T) -> Result<(T, T), Error>
pub fn laguerre_gauss_intensity<T: Float>(p: u32, l: i32, r: T, phi: T, z: T, waist_radius: T, wavelength: T, index: T) -> Result<T, Error>
pub fn elliptical_gauss_amplitude<T: Float>(x: T, y: T, z: T, waist_x: T, waist_y: T, z0_x: T, z0_y: T, wavelength: T, index: T) -> Result<(T, T), Error>
```

Sign rule: time factor `exp(-i k z)` with the plane-wave factor left out; transverse phase
`exp(-i k r^2/(2R))`, Gouy phase `exp(+i N atan(z/zR))`, `1/R = z/(z^2 + zR^2)`. The crate already
uses `+atan(z/zR)` (`gouy_phase`) and a positive `1/R` after the waist, so no sign had to change.

Limits: orders (`l`, `m`, `p`, `|l|`) at most `MAX_ORDER = 10000` (a larger order is `InvalidInput`
with the name); `r >= 0`; lengths, wavelength, index finite and above 0 where a waist, wavelength or
index; others finite. Total power is 1, so the field has the unit 1/length.

Measured accuracy (164 oracle rows of `tests/data/modes.tsv`, mpmath at 150 digits, orders up to
100 and 100+100): the largest error is 0.22 eps times the row scale `(1 + |phase| + orders)/w`; the
test bound is 256 eps scale. Intensities integrate to 1 and distinct modes to 0 within 1e-9 on a
grid sum; the paraxial equation holds to 1e-5 of `2 k |du/dz|` by finite differences.

Left out, with the reason:
- `_u` and `_propagate` versions: the phase is many radians and the field has nodes, so a first-order
  rule over the inputs is not useful. A caller who needs it can use `gouy_phase_*_u` for the phase.
- `_f32` names: the functions are generic over `f32` and `f64`.
- No work memory argument: the recurrences keep two values, so nothing is allocated.
- Languages with the five functions now: Rust, C, Go, Ada, WebAssembly and JavaScript, the Excel add-in, Excel XLL, Python, Perl, MATLAB and Octave, R, Fortran, COBOL, C#, and Java.
