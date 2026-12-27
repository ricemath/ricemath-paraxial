# Methods: cardinal

Symbols: `M = [[A, B], [C, D]]` maps the pair (height `y`, slope `u`) of a ray from the input plane to
the output plane. `s` is the object distance before the input plane, `s'` the image distance after the
output plane.

## cardinal_points

Calculates power and the six cardinal points from `M` and the two indices (`r = n_in / n_out`):
`power = -n_out C`, front focal point `D / C`, back focal point `-A / C`, front principal point
`(D - r) / C`, back principal point `(1 - A) / C`, front nodal point `(D - 1) / C`, back nodal point
`(r - A) / C`.

Steps: check the matrix and that both indices are finite and `> 0`; `C = 0` (afocal) gives `NoValue`;
each result is checked to be finite (`NoValue` otherwise).

**Derivation.** The ray vector is (height `y`, angle `t`) and `M = (A, B; C, D)` maps the input plane to
the output plane with determinant `r = n_in / n_out`. Parallel input (`t = 0`): the output is `(A y, C y)`;
the ray crosses the axis at `-A / C` (back focal point) and has again the height `y` at `(1 - A) / C`
(back principal point); the power is `n_out / f' = -n_out C`. Parallel output: `C y + D t = 0`; the input
ray crosses the axis at `D / C` (front focal point), and its height equals the output height
`A y + B t = -(r / C) t` at `(D - r) / C` (front principal point). Nodal points: the output angle equals
the input angle for a ray through the axis at `z` with `-C z + D = 1`, so `z = (D - 1) / C`; it leaves
through the axis at `A z - B = (A D - B C - A) / C = (r - A) / C`. These are the formulas of the method
section. Test: `cardinal_points_formulas_and_inverse` in `tests/citation_values.rs`.

## system_image

Calculates image distance and magnification of an object at distance `s` before the input plane.

Equations: `s' = -(A s + B) / (C s + D)` and `m = (A D - B C) / (C s + D)`.

Steps: check the matrix and that `s` is finite. If `C s + D` is exactly zero the result is `NoValue`
(image at infinity). Both results are checked to be finite.

**Derivation.** Start from two facts: the ray relation `(y', u') = M (y, u)` and the definition of an
image: all rays from one object point meet in one image point, so the height at the image plane does
not depend on the slope. Free space of length `s` before the system is `P(s) = [[1, s], [0, 1]]`.
The matrix from the object plane to the output plane is `M P(s) = [[A, A s + B], [C, C s + D]]`. Free
space `s'` behind it gives `[[A + s' C, (A s + B) + s' (C s + D)], [C, C s + D]]`. The height at the
image plane is `(A + s' C) y_o + ((A s + B) + s' (C s + D)) u_o`, with `y_o = 0` for the object point on
the axis. It does not depend on `u_o` when `(A s + B) + s' (C s + D) = 0`, so
`s' = -(A s + B) / (C s + D)`. The magnification is the entry `A + s' C` of the same matrix:
`A - C (A s + B) / (C s + D) = (A (C s + D) - C (A s + B)) / (C s + D) = (A D - B C) / (C s + D)`.

## matrix_from_cardinal

Builds the matrix from power, front and back principal points and the two indices: with
`r = n_in / n_out`, `C = -power / n_out`, `A = 1 - C h_back`, `D = r + C h_front`,
`B = (A D - r) / C`.

Steps: check that the three values are finite, the indices finite and `> 0`; `power = 0` gives
`NoValue`; the result matrix is checked to be finite.

**Derivation.** Invert the relations of `cardinal_points`: `power = -n_out C` gives `C = -power / n_out`;
`h_back = (1 - A) / C` gives `A = 1 - C h_back`; `h_front = (D - r) / C` gives `D = r + C h_front`; and
the determinant `A D - B C = r` gives `B = (A D - r) / C`. `power = 0` gives `C = 0`, so division by `C` cannot determine `B` from these data and the
code returns `NoValue`. Test: `cardinal_points_formulas_and_inverse` (the round trip of the matrix).

