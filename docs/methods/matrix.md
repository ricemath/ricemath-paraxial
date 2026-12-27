# Methods: matrix

Symbols: a ray is `(y, u)`, height and slope in the local medium; a matrix is `[[A, B], [C, D]]` and maps
`(y, u)` to `(A y + B u, C y + D u)`. The sign rule is the one of the crate. Each function that builds a
matrix checks its arguments (`InvalidInput` with the name) and that every element of the result is
finite (`NoValue`).

## propagation

Builds `[[1, d], [0, 1]]`.

**Definition.** Free space of length `d`: the slope does not change and the height grows by `d u`.

## thin_lens

Builds `[[1, 0], [-1 / f, 1]]`; `f = 0` gives `InvalidInput`.

**Definition.** The focal length of a thin lens is defined by this matrix: a ray parallel to the axis at
height `y` leaves with slope `-y / f`.

## curved_mirror

Builds `[[1, 0], [-2 c, 1]]` for a mirror of curvature `c = 1 / R` (unfolded path).

**Derivation.** Start from the refraction law of `curved_interface` and treat reflection as refraction into a
medium of index `n2 = -n1` (the usual unfolding). With the surface curvature `c_s` this gives
`u' = ((n1 - n2) c_s / n2) y + (n1 / n2) u = -2 c_s y - u` and `y' = y`. Unfolding the path turns the reversed
direction back, `u_unf = -u'`, so `u_unf = u + 2 c_s y`. The crate gives a concave mirror (it focuses)
a positive curvature `c`, which is the opposite sign of `c_s` (the centre of curvature of a concave
mirror lies before the surface). With `c_s = -c`, `u_unf = u - 2 c y`, which is `[[1, 0], [-2 c, 1]]`.

## curved_interface

Builds `[[1, 0], [(n1 - n2) c / n2, n1 / n2]]` for a spherical surface of curvature `c` between index `n1` (before) and `n2` (after).

**Derivation.** Start from the paraxial law of refraction `n1 i1 = n2 i2` with the angles `i1 = u + c y`
and `i2 = u' + c y` (the normal has the slope `-c y`, small angles). Then `n2 u' = n1 u + (n1 - n2) c y`, so
`u' = ((n1 - n2) c / n2) y + (n1 / n2) u`, and the height is unchanged.

## compose

Calculates `second * first`, the matrix product in this order.

**Definition.** The matrix of two elements in series, first then second, is the product `second first`; the
code writes the four entries of the product.

## grin_medium

Builds `[[cos(g L), sin(g L) / g], [-g sin(g L), cos(g L)]]` for a medium with a quadratic index of
gradient constant `g >= 0` and length `L`.

Steps: `g < 0` gives `InvalidInput`; `g = 0` returns `propagation(L)`. Else `x = g L`, `sin` and `cos` from
`libm` in `f64`, and `sin(x) / x` is replaced by `1 - x^2 / 6` when `|x| < 1e-4`; `B = L sinc(x)`.

**Derivation.** Start from the paraxial ray equation of a medium with `n(r) = n0 (1 - g^2 r^2 / 2)`:
`y'' = -g^2 y`. The solution with `y(0) = y0`, `y'(0) = u0` is `y = y0 cos(g z) + (u0 / g) sin(g z)` and
`u = -g y0 sin(g z) + u0 cos(g z)`. At `z = L` this is the matrix above.

## matrix_power

Calculates `M^n` for `n` of type `u32`; `n = 0` gives the identity.

Steps: `n = 1` returns `M`. Otherwise `result = identity`, `power = M`; while `remaining > 0`: if the lowest
bit is set, `result = power * result`; shift right; if `remaining > 0`, `power = power * power`. Each
product is checked to be finite.

**Derivation.** Write `n = sum b_k 2^k`. Then `M^n = prod over set bits of M^(2^k)`, and `M^(2^(k+1)) =
(M^(2^k))^2`. The factors are powers of one matrix, so they commute and the order of the product does not matter.

## system_matrix

Calculates the matrix of a list of elements (first element first): start with the identity and for each
element `m = element * m`.

**Definition.** The system matrix is the product `E_n ... E_2 E_1`; an empty list gives the identity. Each
element is checked to be finite (`InvalidInput` with the name `elements`).

## trace_ray

Calculates `(A y + B u, C y + D u)` for a ray `(y, u)`; the result must be finite.

**Definition.** The matrix acts on the ray as a matrix on the column `(y, u)`.

## real_refract

Refracts a ray with height `y` and slope `t = tan(angle)` at a sphere of curvature `c` from index `n1` to `n2`
without the small-angle step: direction `(l, m) = (t, 1) / sqrt(1 + t^2)`, the point on the sphere
`s = c y^2 / (b + sqrt(b^2 - c^2 y^2))` with `b = m - c y l`, the normal `(-c py, 1 - c pz)`, the vector law of
refraction, and the new slope `dy / dz`.

Steps: errors (`NoValue`) for a ray that misses the near branch, for total internal reflection or no forward
incidence, and for a refracted ray with `dz <= 0`.

**Derivation.** The exact ray through the point `y` of the vertex plane has the unit direction
`(l, m) = (t, 1) / sqrt(1 + t^2)`. The sphere of curvature `c` is `x^2 + z^2 - 2 z / c = 0`, in the
meridian plane `c (py^2 + pz^2) - 2 pz = 0`. With `py = y + s l` and `pz = s m`:
`c s^2 - 2 s (m - c y l) + c y^2 = 0`. The small root is
`s = c y^2 / (b + sqrt(b^2 - c^2 y^2))`, `b = m - c y l` (the form without cancellation; it is right also
for `c = 0`). The unit normal is `(-c py, 1 - c pz)` (its length is 1 by the equation of the sphere).
Snell's law in vector form: `e = n1 / n2`, `ci = d . N`, `ct = sqrt(1 - e^2 (1 - ci^2))`, and
`d' = e d + (ct - e ci) N`: the tangential part is multiplied by `e`, the normal part is set so that the
length stays 1. A negative number under the root is total reflection (`NoValue`). The new slope is
`d'_y / d'_z`. Test: `real_refract_obeys_snell_in_vector_form` in `tests/citation_values.rs`.

## real_transfer

Calculates `(y + d t, t)` for a ray `(y, t)` with `t` the slope.

**Definition.** Straight-line transfer of a ray over the distance `d`: the slope is constant and the height
changes by `d t`.

## determinant

Calculates `A D - B C`; the result must be finite.

**Definition.** The determinant of a 2 by 2 matrix is `A D - B C`.
