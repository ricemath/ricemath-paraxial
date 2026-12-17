# paraxial for R

@LANGUAGES@

`ricemath.paraxial` is the R package of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.

The package calls the C library of `ricemath-paraxial`.

[Source folder](https://github.com/ricemath/ricemath-paraxial/tree/main/r)

## Install

You need R, a C compiler and the Rust tool `cargo`.
Get the source, build the C library, then install the package:

```sh
git clone https://github.com/ricemath/ricemath-paraxial.git
cd ricemath-paraxial
cargo build --release -p ricemath-paraxial-capi
RICEMATH_CAPI_INCLUDE="$PWD/capi/include" RICEMATH_CAPI_LIBDIR="$PWD/target/release" R CMD INSTALL r
```

Keep the folder `target/release` in its place. The package loads the C library from there.

## Example

A lens has a focal length of 0.1 metres. An object is 0.2 metres in front of it.

```r
library(ricemath.paraxial)
thin_lens_image(0.1, 0.2)
```

Output:

```
     distance magnification 
          0.2          -1.0 
```

The image is 0.2 metres behind the lens. It is upside down and has the same size.

## How to read an error

When an input is not valid, the function stops with an R error of class `paraxial_error`.
Your R session goes on. The error holds these parts:

- `status`: the status number of the C library.
- `kind`: the kind of the error, as text.
- `field`: the name of the input or value that is not valid.
- `reason`: why it is not valid.

```r
result <- tryCatch(thin_lens(0), paraxial_error = function(e) e)
result$field
```

An input of the wrong length or type gives a plain R error.

## Values in and out

Lengths use one length unit of your choice. Use the same unit for all lengths in one call.

- A ray matrix is a vector of 4 numbers: `c(a, b, c, d)`.
- A ray is `c(height, slope)`.
- A q parameter is `c(re, im)`.
- A waist is `c(radius, position)`.
- Seidel sums are `c(spherical, coma, astigmatism, petzval, distortion)`.
- `system_matrix` takes a list of ray matrices.

A result with more than one number is a named vector.

Each function also has a form with `_f32` at the end of its name. It computes in single precision.
The function `library_version` gives the version of the C library.
The function `determinant` of this package hides the R function of the same name. Use `base::determinant` for the R one.

The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel

@REFERENCE@

## Release notes

### @VERSION@

First version of the R package.

@FOOTER@
