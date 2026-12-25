# Methods: types

## Constructors

`RayMatrix::new(a, b, c, d)`, `Ray::new(height, slope)`, `Complex::new(re, im)` and
`Waist::new(radius, position)` store their arguments in the fields of the same name.

**Definition.** `RayMatrix` is the 2 by 2 matrix `[[a, b], [c, d]]` of the ray transfer; `Ray` is the
pair (height, slope); `Complex` is a pair (real part, imaginary part); `Waist` is a pair (radius,
position). The constructors check nothing and calculate nothing: the functions that take these
values check them.

## RayMatrix::identity

Builds the matrix `[[1, 0], [0, 1]]`.

**Definition.** The identity matrix leaves every ray unchanged: `[[1,0],[0,1]] (y, u) = (y, u)`. It
is the start value of `system_matrix` and `matrix_power`.
