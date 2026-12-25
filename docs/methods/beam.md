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

Source: the q law is the published ABCD law of Kogelnik and Li. Nobody read that source, so the
locator is "missing" and the function stays in the gap list. This repository does not derive it.

## waist_after_system

Calculates the waist radius and its position after a system, from the input waist.

Steps: check the matrix and that waist radius, wavelength and both indices are finite and `> 0`, and
that the waist position is finite. Input parameter `q1 = -position + i zR1` with
`zR1 = (pi n_in w0) (w0 / lambda0)`. Apply the q law of `transform_q` (the same `q_law`). If
`Im q2 <= 0` the result is `NoValue`. Output radius `w0' = sqrt(lambda0 / (pi n_out)) sqrt(Im q2)`,
output position `-Re q2`. A part that is not finite gives `NoValue`.

Source: the relation `w0^2 = lambda0 Im q / (pi n)` and the q law are published (Kogelnik and Li,
Siegman); nobody read them. The function stays in the gap list.

## mode_overlap

Calculates the power coupling of two Gaussian beams with the same axis and wavelength from their
beam parameters: `eta = 4 Im q1 Im q2 / ((Re q1 - Re q2)^2 + (Im q1 + Im q2)^2)`.

Steps: both parameters need finite parts and positive imaginary part (else `InvalidInput` with the
name). The difference of the real parts is taken; if it is not finite, all three numbers are halved
first. All three are divided by the largest of `|difference|`, `Im q1`, `Im q2` (this avoids overflow).
`norm = hypot(x, a + b)` and the result is `(2a / norm) (2b / norm)`, limited to at most 1.

Source: the overlap formula is published; nobody read the source. The function stays in the gap list.

## mode_matching_distances

Calculates the two distances of a thin lens of focal length `f` that turn a waist `w_in` into a waist
`w_out`: `f0 = pi n w_in w_out / lambda0`, `x = sqrt((f - f0) f (1 + f0 / f))`,
`d1 = f + (w_in / w_out) x`, `d2 = f + (w_out / w_in) x`.

Steps: check that all five arguments are finite and `> 0`. If `f < f0` the result is `NoValue`
("focal length is below the matching threshold"). The root is the product of three square roots. A
result that is not finite gives `NoValue`.

Source: the formulas are published; nobody read the source. The function stays in the gap list.
