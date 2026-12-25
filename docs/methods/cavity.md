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

Source: published (Kogelnik and Li; Siegman); nobody read the source. The function stays in the gap
list.

## mirror_spot_radii

Calculates the beam radii on mirror 1 and mirror 2: `w1^2 = (lambda0 L / pi) sqrt(g2 / (g1 q))` and
`w2^2 = (lambda0 L / pi) sqrt(g1 / (g2 q))`; confocal: both `sqrt(lambda0 L / pi)`.

Steps: the same checks and stability test as `cavity_waist`; each result checked to be finite.

Source: published (Kogelnik and Li; Siegman); nobody read the source. The function stays in the gap
list.

## gouy_phase_one_pass

Calculates the Gouy phase of one pass from mirror to mirror: `atan2(sqrt(q), s sqrt(p))`, where `s = -1`
when `g1 < 0` and `s = +1` otherwise.

Steps: the same checks and stability test; the result must be finite.

Source: published (Kogelnik and Li); nobody read the source. The function stays in the gap list.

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

Source: that `theta` is the Gouy phase of the round trip is published (Siegman; Kogelnik and Li);
nobody read the source. The function stays in the gap list.
