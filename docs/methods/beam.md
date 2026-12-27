# Methods: beam

Symbols: `A B C D` are the elements of the ray matrix (A and D without unit, B a length, C an inverse
length), `q = z + i zR` is the complex beam parameter (a length), `lambda0` is the vacuum wavelength,
`n` an index. Every length uses one unit. Status of the sources: docs/pages/bibliography.md.

## transform_q

Calculates the beam parameter after a ray matrix: `q' = (A q + B) / (C q + D)`.

Steps in the code: check that all matrix elements are finite, that both parts of `q` are finite and
that `q.im > 0` (else `InvalidInput` with the name). Then `q_law`: numerator `(A q.re + B, A q.im)`,
denominator `(C q.re + D, C q.im)`. If both parts of the denominator are exactly zero the result is
`NoValue`. Else Smith's division: when `|den.re| >= |den.im|` use `r = den.im / den.re`,
`t = den.re + den.im r`, result `((nr + ni r) / t, (ni - nr r) / t)`; otherwise the same with the roles
of the parts exchanged. A result that is not finite gives `NoValue`. A finite result with `im <= 0` is
not rejected here.

**Derivation.** A ray matrix maps `(y, t)` to `(A y + B t, C y + D t)`. A spherical wave of radius
`R = y / t` therefore has `R' = (A R + B) / (C R + D)`. For the complex `q` the two elementary steps
give the same law. Free space of length `d`: `q' = q + d` (from `q' = 1` in `beam_radius`). A thin lens or
curved surface multiplies the field by a phase quadratic in `r`: `1 / q' = 1 / q - 1 / f`. Both are
linear fractional maps of `q`, with the matrices `[[1, d], [0, 1]]` and `[[1, 0], [-1 / f, 1]]`. The
composition follows directly: substituting `(A1 q + B1)/(C1 q + D1)` into the second map gives
numerator `(A2 A1 + B2 C1) q + A2 B1 + B2 D1` and denominator
`(C2 A1 + D2 C1) q + C2 B1 + D2 D1`, the entries of `M2 M1`.
For a refracting interface, the wave number changes. At its paraxial sag `z_s = c r^2/2`, continuity
of the full field `u exp(-i k z)` gives `u2 = u1 exp(i (k2-k1) z_s)`. Comparing quadratic phases gives
`k2/q2 = k1/q1 - (k2-k1)c`, or `1/q2 = e/q1 + (e-1)c`, `e = n1/n2`.
This is exactly the map of `[[1, 0], [(e-1)c, e]]`, including the flat interface `q2 = q1/e`.
Thus the elementary optical matrices, including changes of index, and their products obey `q' = (A q + B) / (C q + D)`. The code evaluates this with Smith's division
(see the steps). Test: `q_law_of_elementary_steps_and_waist_after_system` in `tests/citation_values.rs`.

## waist_after_system

Calculates the waist radius and its position after a system, from the input waist.

Steps: check the matrix and that waist radius, wavelength and both indices are finite and `> 0`, and
that the waist position is finite. Input parameter `q1 = -position + i zR1` with
`zR1 = (pi n_in w0) (w0 / lambda0)`. Apply the q law of `transform_q` (the same `q_law`). If
`Im q2 <= 0` the result is `NoValue`. Output radius `w0' = sqrt(lambda0 / (pi n_out)) sqrt(Im q2)`,
output position `-Re q2`. A part that is not finite gives `NoValue`.

**Derivation.** The law `q' = (A q + B) / (C q + D)` is derived in `transform_q`; it gives the
parameter `q2` just behind the system from `q1 = -position + i zR1`. Behind the system the beam has
`q2(z) = q2 + z`. The waist is where the real part is 0: `z = -Re q2`, and there `zR' = Im q2`. The
waist radius follows from `w0'^2 = lambda0 zR' / (pi n_out)` (the definition of `zR` in
`rayleigh_range`), so `w0' = sqrt(lambda0 / (pi n_out)) sqrt(Im q2)`, as in the steps. `Im q2 <= 0` has
no beam and is `NoValue`.

## mode_overlap

Calculates the power coupling of two Gaussian beams with the same axis and wavelength from their
beam parameters: `eta = 4 Im q1 Im q2 / ((Re q1 - Re q2)^2 + (Im q1 + Im q2)^2)`.

Steps: both parameters need finite parts and positive imaginary part (else `InvalidInput` with the
name). The difference of the real parts is taken; if it is not finite, all three numbers are halved
first. All three are divided by the largest of `|difference|`, `Im q1`, `Im q2` (this avoids overflow).
`norm = hypot(x, a + b)` and the result is `(2a / norm) (2b / norm)`, limited to at most 1.

**Derivation.** Write the fields at the common plane as `u_j = exp(-i k r^2 / (2 q_j))`. The integral
over the plane is `integral exp(-a r^2) 2 pi r dr = pi / a` for `Re a > 0`. For `u1 conj(u2)` the
exponent is `a = i k (1 / q1 - 1 / conj(q2)) / 2`, so the integral is
`2 pi / (i k (1 / q1 - 1 / conj(q2))) = 2 pi q1 conj(q2) / (i k (conj(q2) - q1))`. For `|u_j|^2`
the exponent is `a = -k Im(1 / q_j) = k Im q_j / |q_j|^2` (because `Im(1 / q_j) = -Im q_j / |q_j|^2`),
so the integral is `pi |q_j|^2 / (k Im q_j)`.
The coupling is `|first|^2 / (product of the two norms)`:
`4 pi^2 |q1|^2 |q2|^2 / (k^2 |q1 - conj(q2)|^2) * k^2 Im q1 Im q2 / (pi^2 |q1|^2 |q2|^2)
= 4 Im q1 Im q2 / |q1 - conj(q2)|^2`, and `|q1 - conj(q2)|^2 = (Re q1 - Re q2)^2 + (Im q1 + Im q2)^2`.
The code evaluates this form with a scaling that avoids overflow. Test:
`mode_matching_distances_make_the_second_waist` in `tests/citation_values.rs` (value and `eta = 1`).

## mode_matching_distances

Calculates the two distances of a thin lens of focal length `f` that turn a waist `w_in` into a waist
`w_out`: `f0 = pi n w_in w_out / lambda0`, `x = sqrt((f - f0) f (1 + f0 / f))`,
`d1 = f + (w_in / w_out) x`, `d2 = f + (w_out / w_in) x`.

Steps: check that all five arguments are finite and `> 0`. If `f < f0` the result is `NoValue`
("focal length is below the matching threshold"). The root is the product of three square roots. A
result that is not finite gives `NoValue`.

**Derivation.** A lens `f` lies between the two waists, with `zR1 = pi n w_in^2 / lambda0` and
`zR2 = pi n w_out^2 / lambda0`. By the lens law of `transform_q`, `q2 = f q1 / (f - q1)` with
`q1 = d1 + i zR1` (the lens is `d1` after the first waist) and `q2 = -d2 + i zR2` (the second waist is
`d2` after the lens). Then `Im q2 = zR2 = M zR1` with `M = f^2 / ((d1 - f)^2 + zR1^2)`, and
`Re q2 = -d2` gives `d2 - f = M (d1 - f)`. With `M = w_out^2 / w_in^2` and
`f0^2 = zR1 zR2 = (pi n w_in w_out / lambda0)^2` we get
`(d1 - f)^2 = f^2 / M - zR1^2 = (w_in / w_out)^2 (f^2 - f0^2)`. Thus
`d1 = f + (w_in / w_out) x` and `d2 = f + (w_out / w_in) x` with `x = sqrt(f^2 - f0^2)`, which needs
`f >= f0`; the code's `x = sqrt((f - f0) f (1 + f0 / f))` is the same number. Test:
`mode_matching_distances_make_the_second_waist` in `tests/citation_values.rs`.

