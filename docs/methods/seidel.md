# Methods: seidel

Symbols: a surface has curvature `c` and index `n` before, `n2` after. `(h, u)` is the marginal ray and
`(hb, ub)` the chief ray at the surface. The five sums are spherical, coma, astigmatism, Petzval and
distortion. The sources of this module (Welford) were not read by anyone, so each function stays in the gap
list; the formulas below are written from the code.

## surface_seidel

Calculates the five sums of one surface. With `a = n (h c + u)`, `ab = n (hb c + ub)`, `dn = (n - n2) / (n n2)`,
`dn2 = (n - n2)(n + n2) / (n n2)^2`, `du = a dn2 - h c dn`, `lag = ab h - a hb`:
spherical `-a^2 h du`, coma `-a ab h du`, astigmatism `-ab^2 h du`, Petzval `-lag^2 c dn`, distortion
`ab hb c (2 h ab - hb a) dn - ab^3 h dn2`. Each result must be finite (`NoValue`).

## system_seidel

Calculates the sums of a system: for each surface the sums of `surface_seidel`, added, after tracing the
marginal and the chief ray through the surface (`curved_interface`) and the gap (`propagation`).

Steps: `indices` has one more element than `curvatures`; `gaps` has one fewer; all finite, indices `> 0`
(`InvalidInput` with the name). After each surface the running total is checked to be finite.

## stop_shift_seidel

Calculates the sums after a shift `e` of the stop: spherical and Petzval unchanged; coma `S_II + e S_I`;
astigmatism `S_III + 2 e S_II + e^2 S_I`; distortion `S_V + e (3 S_III + S_IV) + 3 e^2 S_II + e^3 S_I`.
Inputs and results are checked to be finite.

**Derivation.** Per surface, with `a = n (h c + u)` for the marginal ray and `ab = n (hb c + ub)` for the
chief ray, the sums are `S_I = a^2 K`, `S_II = a ab K`, `S_III = ab^2 K`, `S_IV` (Petzval) and
`S_V = (ab / a) (S_III + S_IV)`, with `K` a factor of the marginal ray alone. A shift of the stop adds
`e` times the marginal ray to the chief ray (each ray is a linear combination of two rays and the
Lagrange invariant stays): `hb' = hb + e h`, `ab' = ab + e a`, the same `e` for all surfaces. Then
`S_II' = a (ab + e a) K = S_II + e S_I` and `S_III' = (ab + e a)^2 K = S_III + 2 e S_II + e^2 S_I`;
`S_I` and `S_IV` do not change. `S_V' = ((ab + e a) / a) (S_III' + S_IV) = S_V + e (3 S_III + S_IV)
+ 3 e^2 S_II + e^3 S_I`, using `(ab / a) S_II = S_III` and `(ab / a) S_I = S_II`. These relations are
linear in the sums, so they hold for the sum over the surfaces of a system. Test:
`stop_shift_matches_the_shifted_ray_definition` in `tests/citation_values.rs`.

## thin_lens_seidel

Calculates the sums of a thin lens of power `phi`, index `n`, shape `X`, position factor `Y`, ray height `H` and
Lagrange invariant `L`: with `d = n - 1`, `hp = H^2 phi`,
`bracket = (n/d)^2 + (n + 2) X^2 / (n d^2) + 4 (n + 1) X Y / (n d) + (3 n + 2) Y^2 / n`:
spherical `hp^2 phi bracket / 4`, coma `hp phi L ((n + 1) X / (n d) + (2 n + 1) Y / n) / 2`, astigmatism
`L^2 phi`, Petzval `L^2 phi / n`, distortion 0. `phi = 0` gives `InvalidInput`.

## best_form_shape

Calculates the shape `X = -2 (n - 1) (n + 1) / (n + 2) Y` for the lens of best form at position factor `Y`.
