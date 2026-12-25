# Methods: lens

Symbols: `c1 c2` surface curvatures (inverse radius), `t` thickness, `n` lens index, `n0` index of the
medium on both sides, `p1 = (n - n0) c1`, `p2 = (n0 - n) c2`. The matrix is the non-reduced ray matrix of
the crate: the slope `u` is the slope in the local medium, so `curved_interface` has `D = n_before / n_after`.
Each function checks that its arguments are finite (indices `> 0`, thickness `>= 0`) and that its
results are finite (`InvalidInput` with the name, or `NoValue`).

## thick_lens_matrix

Calculates the matrix of a thick lens: `A = 1 - t p1 / n`, `B = t n0 / n`, `C = -P / n0`,
`D = 1 - t p2 / n`, with the total power `P = p1 + p2 - t p1 p2 / n`.

**Derivation.** Start from the three element matrices of this crate (each derived in docs/methods/matrix.md):
refraction at surface 1 `R1 = curved_interface(c1, n0, n) = [[1, 0], [(n0 - n) c1 / n, n0 / n]]`, free space
`T = [[1, t], [0, 1]]`, refraction at surface 2 `R2 = [[1, 0], [(n - n0) c2 / n0, n / n0]]`, and the matrix
of the whole lens `M = R2 T R1`. First `T R1 = [[1 + t C1, t D1], [C1, D1]]` with `C1 = -p1 / n`,
`D1 = n0 / n`. Then `M = [[1 + t C1, t D1], [C2 (1 + t C1) + D2 C1, C2 t D1 + D2 D1]]` with
`C2 = (n - n0) c2 / n0 = -p2 / n0` and `D2 = n / n0`. Then `A = 1 + t C1 = 1 - t p1 / n`, `B = t D1 = t n0 / n`,
`D = C2 t D1 + D2 D1 = -t p2 / n + 1`, and `C = C2 + t C1 C2 + D2 C1`, where `C1 = -p1 / n`,
`D2 C1 = -p1 / n0` and `t C1 C2 = t p1 p2 / (n n0)`. So `C = -(p1 + p2 - t p1 p2 / n) / n0 = -P / n0`.

## thick_lens_focal_length

Calculates `f = n0 / P` with `P` as above.

**Derivation.** Start from the definition used in `thin_lens`: a lens of matrix `[[.., ..], [C, ..]]` in a
medium of equal index on both sides has focal length `f = -1 / C` (the thin-lens entry is `C = -1 / f`).
`thick_lens_matrix` has `C = -P / n0`, so `f = n0 / P`. The code computes `P` and divides `n0` by it.

## thin_lens_image

Calculates image distance `s'` and magnification `m` of a thin lens for object distance `s`.

Steps: `s' = f / (1 - f / s)` when `|s| >= |f|`, else `s' = s / (s / f - 1)`; `m = f / (f - s)`.

**Derivation.** Start from `system_image` (docs/methods/cardinal.md) and the thin-lens matrix
`[[1, 0], [-1 / f, 1]]` (`A = 1, B = 0, C = -1 / f, D = 1`). Then `s' = -s / (1 - s / f) = s f / (s - f)`
and `m = 1 / (1 - s / f) = f / (f - s)`. Both branches of the code equal `s f / (s - f)`; the choice of
branch avoids a division that overflows.

## abbe_number

Calculates `V = (n_d - 1) / (n_F - n_C)`.

**Definition.** The Abbe number is defined as `V = (n_d - 1) / (n_F - n_C)` with the indices at the d, F and C lines.

## partial_dispersion

Calculates `P = (n_short - n_long) / (n_F - n_C)`.

**Definition.** The relative partial dispersion is defined as the index difference of two lines divided by `n_F - n_C`.

## axial_colour

Calculates `f / V`, the first-order difference `f_C - f_F` of the focal length of a thin lens.

**Derivation.** Start from the thin lens power `phi = (n - 1) k` (`k` a constant of the surfaces) and
`f = 1 / phi`. Then `df / dn = -f / (n - 1)`. For the change `n_F - n_C` at `n = n_d`, to first order,
`f_F - f_C = -f (n_F - n_C) / (n_d - 1) = -f / V`, so `f_C - f_F = f / V`.

## achromat_powers

Calculates the two thin-lens powers `phi1 = phi V1 / (V1 - V2)` and `phi2 = -phi V2 / (V1 - V2)`.
Equal Abbe numbers give `InvalidInput`.

**Derivation.** Start from two conditions for two thin lenses in contact: the powers add, `phi1 + phi2 = phi`,
and the first-order colour change vanishes, `phi1 / V1 + phi2 / V2 = 0` (the change of `phi_i` between F and
C is `phi_i / V_i`, see `axial_colour`). The second gives `phi2 = -phi1 V2 / V1`. Insert in the first:
`phi1 (1 - V2 / V1) = phi`, so `phi1 = phi V1 / (V1 - V2)` and `phi2 = -phi V2 / (V1 - V2)`.

## secondary_spectrum

Calculates `f (P1 - P2) / (V1 - V2)`, the first-order difference `f_long - f_short` of the focal length of an
achromat. Equal Abbe numbers give `InvalidInput`.

**Derivation.** Start from `achromat_powers`. The change of power of lens `i` between the short and the long
wavelength is `phi_i P_i / V_i` (from `P_i V_i^-1 = (n_s - n_l) / (n_d - 1)`). The sum is
`phi1 P1 / V1 + phi2 P2 / V2 = phi (P1 - P2) / (V1 - V2)`. With `f = 1 / phi`, `f_s - f_l = -f^2 d(phi)` to
first order, so `f_l - f_s = f (P1 - P2) / (V1 - V2)`.
