# Methods: gaussian

Symbols: `w0` waist radius, `lambda0` vacuum wavelength, `n` index, `zR` Rayleigh range, `z` distance
from the waist, `w(z)` beam radius, `R(z)` wavefront radius, `psi(z)` Gouy phase, `q = z + i zR` the
complex beam parameter with `1 / q = 1 / R - i lambda0 / (pi n w^2)`. Every length uses one unit. Each
function checks that its lengths and `n` are finite and `> 0` (else `InvalidInput` with the name) and
that the result is finite (else `NoValue`).

## rayleigh_range

Calculates `zR = pi n w0^2 / lambda0`, in the code `((pi n) w0) (w0 / lambda0)`.

**Definition.** The Rayleigh range of a Gaussian beam is defined as `zR = pi n w0^2 / lambda0`; it is the
distance at which the beam area is twice the waist area (see `beam_radius`).

## beam_radius

Calculates `w(z) = w0 sqrt(1 + (z / zR)^2)`, in the code `w0 hypot(1, z / zR)`.

Steps: `w0` and `zR` finite and `> 0`, `z` finite.

Source: the radius law of the Gaussian beam is published (Kogelnik and Li; Siegman); nobody read the
source. The function stays in the gap list.

## wavefront_curvature

Calculates the curvature `1 / R(z) = z / (z^2 + zR^2)`, in the code `(z / h) / h` with `h = hypot(z, zR)`.

**Derivation.** Start from the wavefront radius `R(z) = z (1 + (zR / z)^2)` of the Gaussian beam (the
published formula; no source was read). Then `R = (z^2 + zR^2) / z`, so `1 / R = z / (z^2 + zR^2)`. The
form with `h` has no division by `z`, so the curvature is 0 at `z = 0`.

## gouy_phase

Calculates `psi(z) = atan(z / zR)`, in the code `atan2(z, zR)`.

Source: the Gouy phase of the fundamental mode is published (Kogelnik and Li; Siegman); nobody read the
source. The function stays in the gap list.

## divergence_half_angle

Calculates `theta = lambda0 / (pi n w0)`.

**Derivation.** Start from `w(z) = w0 sqrt(1 + (z / zR)^2)` (see `beam_radius`; stated, not read) and
the definition `zR = pi n w0^2 / lambda0`. For `z >> zR`, `w(z) / z -> w0 / zR`. Insert `zR`:
`w0 / zR = lambda0 / (pi n w0)`. The half angle is this limit of `w(z) / z`.

## waist_from_beam

Calculates the waist radius and position from the beam radius `w` and the curvature `c = 1 / R` at one
plane.

Steps: `b = (lambda0 / (pi n w)) / w`; `h = hypot(c, b)`; `zq = (c / h) / h`; `zr = (b / h) / h`;
radius `sqrt(lambda0 / (pi n)) sqrt(zr)`; position `-zq`. Checks: `w` and `lambda0`, `n` finite and
`> 0`, `c` finite; results finite.

**Derivation.** Start from `1 / q = c - i b` with `b = lambda0 / (pi n w^2)` (the definition of `q`
above), `q = z + i zR` and `zR = pi n w0^2 / lambda0`. Then `q = 1 / (c - i b) = (c + i b) / (c^2 + b^2)`.
With `h^2 = c^2 + b^2`: `z = c / h^2` and `zR = b / h^2`. The waist is `w0^2 = lambda0 zR / (pi n)`, so
`w0 = sqrt(lambda0 / (pi n)) sqrt(zR)`. The plane is at `z` from the waist, so the waist is at `-z`
from the plane.

## rayleigh_range_m2

Calculates `zR = pi n w0^2 / (M2 lambda0)` for a beam with beam quality `M2 >= 1` (checked, else
`InvalidInput` for `m2`).

Source: the embedded Gaussian beam rule (`lambda0 -> M2 lambda0`) is published (Siegman); nobody read
the source. The function stays in the gap list.

## divergence_half_angle_m2

Calculates `theta = M2 lambda0 / (pi n w0)` with `M2 >= 1`.

Source: as `rayleigh_range_m2`; nobody read the source. The function stays in the gap list.

## gouy_phase_hermite_gauss

Calculates `(m + n + 1) psi(z)` with `psi` from `gouy_phase`; orders `m`, `n` are `u32`. The factor is
formed in `f64`.

Source: published (Siegman); nobody read the source. The function stays in the gap list.

## gouy_phase_laguerre_gauss

Calculates `(2 p + |l| + 1) psi(z)` with `psi` from `gouy_phase`; `p` is `u32`, `l` is `i32` (`|l|` as
`u32`). The factor is formed in `f64`.

Source: published (Siegman); nobody read the source. The function stays in the gap list.
