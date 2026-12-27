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

**Derivation.** Start from the paraxial wave equation in a medium with `k = 2 pi n / lambda0`: the field is
`u exp(-i k z)` with `u_xx + u_yy - 2 i k u_z = 0`. Try `u = A(z) exp(-i k r^2 / (2 q(z)))`, `r^2 = x^2 + y^2`.
Then `u_xx + u_yy = (-2 i k / q + (-i k / q)^2 r^2) u` (the two axes each give `-i k / q`, and the
gradient part gives `(-i k x / q)^2`), and `u_z = (A' / A + i k r^2 q' / (2 q^2)) u`. Put both in the
equation. The terms with `r^2`: `-k^2 / q^2 - 2 i k (i k q' / (2 q^2)) = (-k^2 + k^2 q') / q^2 = 0`, so
`q' = 1`. The terms without `r`: `-2 i k / q - 2 i k A' / A = 0`, so `A' / A = -1 / q`. Thus `q = z + c`;
with the waist at `z = 0` and `q(0) = i zR` this is `q = z + i zR`, and `A = i zR / q` (it has `A(0) = 1`
and `A' / A = -1 / q`). Define `w` and `R` by `1 / q = 1 / R - i lambda0 / (pi n w^2)` (so
`exp(-i k r^2 / (2 q)) = exp(-i k r^2 / (2 R)) exp(-r^2 / w^2)`: the amplitude is `1 / e` at `r = w`).
Now `1 / q = (z - i zR) / (z^2 + zR^2)`, so `Im(1 / q) = -zR / (z^2 + zR^2) = -lambda0 / (pi n w^2)` and
`w^2 = (lambda0 / (pi n)) (z^2 + zR^2) / zR`. At `z = 0` this is `w0^2 = lambda0 zR / (pi n)`, which is
the definition of `zR` (see `rayleigh_range`); so `w^2 = w0^2 (1 + z^2 / zR^2)`, and the code's
`w0 hypot(1, z / zR)` is its square root. The real part gives `1 / R = z / (z^2 + zR^2)`, as in
`wavefront_curvature`. Test: `tests/citation_values.rs` (residual of the equation by central
differences for the modes that contain this beam as the lowest mode).

## wavefront_curvature

Calculates the curvature `1 / R(z) = z / (z^2 + zR^2)`, in the code `(z / h) / h` with `h = hypot(z, zR)`.

**Derivation.** Start from the wavefront radius `R(z) = z (1 + (zR / z)^2)` of the Gaussian beam (the
published formula; no source was read). Then `R = (z^2 + zR^2) / z`, so `1 / R = z / (z^2 + zR^2)`. The
form with `h` has no division by `z`, so the curvature is 0 at `z = 0`.

## gouy_phase

Calculates `psi(z) = atan(z / zR)`, in the code `atan2(z, zR)`.

**Derivation.** Start from the solution of `beam_radius`: `u = A exp(-i k r^2 / (2 q))` with
`q = z + i zR` and `A = i zR / q`. Then `A = i zR / (z + i zR) = 1 / (1 - i z / zR)`. The phase of
`1 - i z / zR` is `-atan(z / zR)`, so the phase of `A` is `+atan(z / zR)`. This extra phase of the
on-axis field, besides `-k z` of the plane wave, is the Gouy phase `psi(z) = atan(z / zR)`; the code
computes it as `atan2(z, zR)` (`zR > 0`, so the same value and no division). Its slope is
`psi' = zR / (z^2 + zR^2) = 2 / (k w^2)` with `w^2` of `beam_radius`.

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

**Derivation.** Start from the definition of the beam quality, `M2 = pi n w0 theta / lambda0`, where `w0`
is the waist radius and `theta` the far-field half angle of the real beam. The Gaussian beam has
`M2 = 1`: from `w = w0 sqrt(1 + z^2 / zR^2)` the limit `w / z -> w0 / zR` gives `theta = w0 / zR =
lambda0 / (pi n w0)`. For a real beam the second moments in free space are a quadratic polynomial of
`z`, so `w^2 = w0^2 + theta^2 z^2` with `theta = M2 lambda0 / (pi n w0)` from the definition. The
distance where `w^2 = 2 w0^2` is `z = w0 / theta`. This is the Rayleigh range, the same rule as for the
Gaussian beam: `zR = w0 / theta = pi n w0^2 / (M2 lambda0)`, the code's formula (the Gaussian
`rayleigh_range` with `lambda0` replaced by `M2 lambda0`). `M2 >= 1` is checked by the code.

## divergence_half_angle_m2

Calculates `theta = M2 lambda0 / (pi n w0)` with `M2 >= 1`.

**Derivation.** The definition of the beam quality is `M2 = pi n w0 theta / lambda0` (see
`rayleigh_range_m2`; for the Gaussian beam `M2 = 1` and `theta = lambda0 / (pi n w0)`, see
`divergence_half_angle`). Solving it for `theta` gives `theta = M2 lambda0 / (pi n w0)`, the formula of
the code. The product `theta zR = w0` holds with `zR` of `rayleigh_range_m2`, which is the statement
that `w^2 = w0^2 + theta^2 z^2` doubles at `z = zR`.

## gouy_phase_hermite_gauss

Calculates `(m + n + 1) psi(z)` with `psi` from `gouy_phase`; orders `m`, `n` are `u32`. The factor is
formed in `f64`.

**Derivation.** The equation of `beam_radius` separates: `u = X(x, z) Y(y, z)` with `X_xx = 2 i k X_z`
and the same for `Y`. In one dimension put `X = w^(-1/2) h(s) exp(-i k x^2 / (2 q)) exp(i (l + 1/2) psi)` with
`s = sqrt(2) x / w` and `psi` the Gouy phase. With `psi' = zR / (z^2 + zR^2) = 2 / (k w^2)` the equation
becomes `h'' - 2 s h' + 2 l h = 0`, the Hermite equation, so `h = H_l`; the derivative steps are in
`docs/methods/modes.md#hermite_gauss_amplitude`. The factor `w^(-1/2)` comes
with the half of the fundamental Gouy phase (`A^(1/2)` in one dimension). So the phase of the axis
factor is `(l + 1/2) psi` and that of `Y` is `(m + 1/2) psi`. The total is `(l + m + 1) psi`. The
code forms the factor `m + n + 1` in `f64` and multiplies it with `psi` of `gouy_phase`. Test:
`tests/citation_values.rs`, `hermite_gauss_solves_the_paraxial_equation` (residual by central
differences of the amplitude whose phase this function gives).

## gouy_phase_laguerre_gauss

Calculates `(2 p + |l| + 1) psi(z)` with `psi` from `gouy_phase`; `p` is `u32`, `l` is `i32` (`|l|` as
`u32`). The factor is formed in `f64`.

**Derivation.** In polar coordinates the equation of `beam_radius` for `u = (1 / w) t^(a / 2) L(t)
exp(-i k r^2 / (2 q)) exp(-i l phi) exp(i N psi)` with `t = 2 r^2 / w^2`, `a = |l|` and `N = 2 p + a + 1`
becomes, with `psi' = 2 / (k w^2)`, `t L'' + (a + 1 - t) L' + p L = 0`, the associated Laguerre
equation, so `L = L_p^a`. The Gouy phase is `N psi = (2 p + |l| + 1) psi`; the code forms the factor in
`f64` with `|l|` as `u32`. Test: `laguerre_gauss_solves_the_paraxial_equation` in
`tests/citation_values.rs`.

