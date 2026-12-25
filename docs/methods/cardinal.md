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

Source: textbook relations (Born and Wolf); nobody read the source. The function stays in the gap
list and is not derived here.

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

Source: it inverts the relations of `cardinal_points` (Born and Wolf, not read). The function stays in
the gap list.
