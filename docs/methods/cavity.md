# Methods: cavity

Symbols: `L` cavity length, `c1 c2` mirror curvatures (inverse radius, the sign rule of the crate),
`u_i = L c_i`, `g_i = 1 - u_i`. A two-mirror cavity is stable when `0 < g1 g2 < 1`. The code writes this as
`p = g1 g2 > 0` and `q = u1 + u2 - u1 u2 > 0` (`1 - g1 g2 = q`). The confocal case `g1 = g2 = 0` (both
exactly zero) is stable and has its own branch. Any other cavity gives `NoValue`
("the cavity is not stable").

## g_parameter

Calculates `g = 1 - L c`.

Steps: check `L` finite and `> 0` and `c` finite; the result must be finite (`NoValue` otherwise).

**Definition.** `g = 1 - L / R` with `c = 1 / R` is the definition of the cavity g parameter.

## cavity_waist

Calculates the waist radius and its position (measured from mirror 1) of the fundamental mode.

Equations (stable, not confocal): `w0 = sqrt((lambda0 L / pi) sqrt(p q) / |den|)` with
`den = u1 + u2 - 2 u1 u2`, and position `L g2 u1 / den`. Confocal: `w0 = sqrt(lambda0 L / (2 pi))`,
position `L / 2`.

Steps: check `L` and `lambda0` finite and `> 0`, curvatures finite; stability test above; each result
checked to be finite.

**Derivation.** Mirrors of radii `R1`, `R2` at the distance `L`, `g_i = 1 - L / R_i`. The mode repeats
itself when its wavefront radius equals the mirror radius at each mirror. With the waist at `t1` from
mirror 1 and `t2 = L - t1` from mirror 2, `R(z) = z + zR^2 / z` from `beam_radius` gives
`t_i + zR^2 / t_i = R_i`. With `D = g1 + g2 - 2 g1 g2` (the code's `den = u1 + u2 - 2 u1 u2`, the same
number with `u_i = 1 - g_i`) the solution is `t1 = L g2 (1 - g1) / D` (the code's `L g2 u1 / den`) and
`zR^2 = L^2 g1 g2 (1 - g1 g2) / D^2`. Check: `t1^2 + zR^2 = L^2 g2 (g2 (1 - 2 g1) + g1) / D^2 = L^2 g2 / D
= t1 L / (1 - g1) = t1 R1`, which is the equation of mirror 1. Then `w0^2 = lambda0 zR / pi`, so
`w0 = sqrt((lambda0 L / pi) sqrt(p q) / |den|)` with `p = g1 g2` and `q = 1 - p`. Confocal
`g1 = g2 = 0`: `t1 = L / 2`, `zR = L / 2` (`R_i = L`), `w0^2 = lambda0 L / (2 pi)`. Test:
`cavity_mode_repeats_at_the_mirrors` in `tests/citation_values.rs`.

## mirror_spot_radii

Calculates the beam radii on mirror 1 and mirror 2: `w1^2 = (lambda0 L / pi) sqrt(g2 / (g1 q))` and
`w2^2 = (lambda0 L / pi) sqrt(g1 / (g2 q))`; confocal: both `sqrt(lambda0 L / pi)`.

Steps: the same checks and stability test as `cavity_waist`; each result checked to be finite.

**Derivation.** Take `t1`, `zR` and `w0^2 = lambda0 zR / pi` from `cavity_waist`. On mirror 1,
`w1^2 = w0^2 (1 + t1^2 / zR^2) = lambda0 (zR^2 + t1^2) / (pi zR)`. With `zR^2 + t1^2 = t1 R1 =
L^2 g2 / D` and `zR = L sqrt(g1 g2 (1 - g1 g2)) / |D|` this is
`w1^2 = (lambda0 L / pi) sqrt(g2 / (g1 (1 - g1 g2)))`. Mirror 2 follows by the exchange of 1 and 2.
Confocal: `w1^2 = w2^2 = lambda0 L / pi`. Test: `cavity_mode_repeats_at_the_mirrors`.

## gouy_phase_one_pass

Calculates the Gouy phase of one pass from mirror to mirror: `atan2(sqrt(q), s sqrt(p))`, where `s = -1`
when `g1 < 0` and `s = +1` otherwise.

Steps: the same checks and stability test; the result must be finite.

**Derivation.** The Gouy phase of one pass is the difference of `psi = atan(z / zR)` (see `gouy_phase`)
at the two mirrors: `psi = atan(t1 / zR) + atan(t2 / zR)`. By the addition rule
`tan psi = L zR / (zR^2 - t1 t2)`. With the results of `cavity_waist`,
`zR^2 - t1 t2 = L^2 g1 g2 / D`, so `tan psi = (D / |D|) sqrt((1 - g1 g2) / (g1 g2))`. `D` has the sign
of `g1` (`g1` and `g2` have the same sign in a stable cavity). With `p = g1 g2` and `s = sign(g1)`:
`psi = atan2(sqrt(1 - p), s sqrt(p))`, the code's formula (the root of `q = 1 - p` over `s sqrt(p)`).
Test: `cavity_mode_repeats_at_the_mirrors`.

## round_trip_stability

Calculates the half trace `t = (A + D) / 2` of the round-trip matrix.

Steps: check the matrix; if `|t| >= 1` or `B` is exactly zero the result is `NoValue` ("no stable
mode"). The half trace is computed as `A/2 + D/2`.

**Definition.** The function returns the half trace `(A + D) / 2` of the round-trip matrix. The cavity is
stable when `|t| < 1`; the code adds the case `B = 0`, which has no mode with finite `q`.

## round_trip_q

Calculates the beam parameter `q` that the round trip reproduces, with `Im q > 0`.

Steps: `t` from `round_trip_stability`; `s = sqrt((1 - t)(1 + t))`; `h = D/2 - A/2`;
`norm = hypot(h, s)`; `re = (B / norm)(h / norm)`; `im = (|B| / norm)(s / norm)`. A result that is not
finite or has `im <= 0` gives `NoValue`.

**Derivation.** Start from the q law `q = (A q + B) / (C q + D)` and `A D - B C = 1` (the code assumes the
determinant is 1). It gives `C q^2 + (D - A) q - B = 0`, so `q = (-(D - A) +- sqrt((D - A)^2 + 4 B C)) / (2 C)`.
With `A D - B C = 1`, `(D - A)^2 + 4 B C = (A + D)^2 - 4 = -4 s^2`, so with `h = (D - A)/2`:
`q = (-h +- i s) / C`. Also `h^2 + s^2 = (D - A)^2/4 + 1 - (A + D)^2/4 = 1 - A D = -B C`. So
`norm^2 = -B C = |B| |C|`, hence `-h / C = B h / norm^2` and `s / |C| = |B| s / norm^2`. The root with
`Im q > 0` is `q = B h / norm^2 + i |B| s / norm^2`, the code's `re` and `im`.

## round_trip_gouy

Calculates the round-trip Gouy phase `theta` in `(0, 2 pi)` with `cos theta = t`.

Steps: `t` as above; `phase = atan2(sqrt((1 - t)(1 + t)), t)`; the result is `phase` when `B > 0` and
`2 pi - phase` otherwise.

**Derivation.** The round-trip matrix has `A D - B C = 1` and the half trace `t`. Its eigenvalues
`lambda` solve `lambda^2 - 2 t lambda + 1 = 0`; for `|t| < 1` they are `exp(+-i theta)` with
`2 cos theta = 2 t` (checked by `round_trip_stability`). The matrix is a rotation by `theta` in the
normalised phase space: `M = cos(theta) I + sin(theta) J` with `J` of determinant 1 and trace 0, and
`B = beta sin(theta)` with `beta > 0` (the root with `Im q > 0` of `round_trip_q`). The sign of `B`
therefore gives the sign of `sin(theta)` and selects `theta` in `(0, 2 pi)`. With
`phase = atan2(sqrt((1 - t)(1 + t)), t)` in `(0, pi)`, `theta = phase` for `B > 0` and `2 pi - phase`
otherwise. Test: `round_trip_gouy_of_a_rotation_matrix` in `tests/citation_values.rs`.

