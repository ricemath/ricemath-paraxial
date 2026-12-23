# ricemath-paraxial

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library works out where light goes when it passes through lenses and mirrors.
It also works out how a laser beam grows and shrinks.
You give it plain numbers, such as distances and focal lengths. It gives back numbers.
It handles light that stays close to a straight line, the <abbr title="Light rays that stay close to the main line of the system and make only small angles with it.">paraxial</abbr> case.

### What you can do with it

- Find where a lens makes an image and how large it is: [`thin_lens_image`](#thin_lens_image).
- Join lenses and gaps into one system and follow a ray through it: [`system_matrix`](#system_matrix) and [`trace_ray`](#trace_ray).
- Find how long a laser focus stays narrow: [`rayleigh_range`](#rayleigh_range).
- Find the beam size at a given distance from the focus: [`beam_radius`](#beam_radius).
- Check if two mirrors can hold a steady beam: [`round_trip_stability`](#round_trip_stability).
- Find the focal points of a thick lens or a lens system: [`cardinal_points`](#cardinal_points).
- Rate the main image errors of a lens: [`system_seidel`](#system_seidel).

### Who uses it

- Camera and telescope designers place lenses so that the image is sharp.
- Laser engineers shape a beam and match it to a cavity or a fibre.
- Lab teams plan a bench set-up with lenses and mirrors.
- Students check their hand work in optics courses.

### Main topics

- [Ray matrices](#ray-matrices): small tables of numbers that describe each lens, mirror and gap.
- [Gaussian beams](#gaussian-beams): the size, spread and phase of a laser beam.
- [Beams through systems](#beams-through-systems): how a laser beam changes after lenses, and how to match two beams.
- [Cavities](#cavities): when two mirrors hold a steady beam, and how wide it is on the mirrors.
- [Lenses](#lenses): thick lens matrices, image position, and colour errors.
- [Focal, principal and nodal points](#focal-principal-and-nodal-points): the key places that act like a thin lens for a thick system.
- [Seidel aberrations](#seidel-aberrations): five numbers that rate the main image errors.

### A short worked example

A lens has a focal length of 0.1 metres. An object stands 0.2 metres in front of it.
Call `thin_lens_image(0.1, 0.2)`. The image forms 0.2 metres behind the lens, with magnification -1.
The image is as big as the object and upside down.
Check: 1/0.1 - 1/0.2 = 5, so the image distance is 1/5 = 0.2 metres.

## Words to know

Many terms link to the English Wikipedia article for further reading. The links are reading aids only. They are not sources of the facts in this guide.

- **[Paraxial](https://en.wikipedia.org/wiki/Paraxial_approximation):** describes light rays that stay close to the main line of the system and make only small angles with it.
- **[Optical axis](https://en.wikipedia.org/wiki/Optical_axis):** the straight line through the centre of the lenses and mirrors.
- **[Ray](https://en.wikipedia.org/wiki/Ray_(optics)):** one line of light. Here it has a height above the axis and a slope.
- **Slope:** the angle of a ray to the axis, in radians. For small angles it is nearly the same as the angle itself.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** a unit of angle. A half turn is about 3.14159 radians.
- **[Ray matrix (ABCD matrix)](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis):** a table of four numbers that tells how an optical part changes the height and slope of a ray.
- **[Focal length](https://en.wikipedia.org/wiki/Focal_length):** the distance from a lens to the point where parallel light meets.
- **Curvature:** one divided by the radius of a curved surface. A flat surface has curvature 0.
- **[Refractive index](https://en.wikipedia.org/wiki/Refractive_index):** a number that tells how much a material slows light. Vacuum has index 1.
- **[Wavelength](https://en.wikipedia.org/wiki/Wavelength):** the distance between two crests of a light wave. This library uses the wavelength in vacuum.
- **[Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam):** a laser beam whose brightness is highest in the middle and falls off smoothly to the sides.
- **Waist:** the narrowest place of a beam.
- **Beam radius:** the distance from the beam centre to where the brightness falls to 1/e^2 (about 13.5 percent) of its centre value.
- **[Rayleigh range](https://en.wikipedia.org/wiki/Rayleigh_length):** the distance from the waist over which the beam area doubles.
- **Divergence:** the angle at which a beam spreads out far from its waist.
- **Wavefront curvature:** how much the surface of equal phase of the beam bends at one place.
- **[Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase):** an extra phase shift that a beam gets when it passes through its waist.
- **q parameter:** one complex number that holds both the position and the size of a beam.
- **[M squared (M2)](https://en.wikipedia.org/wiki/M_squared):** a number, 1 or more, that tells how far a real beam is from an ideal Gaussian beam.
- **[Cavity](https://en.wikipedia.org/wiki/Optical_cavity):** a space between two mirrors that traps light.
- **Stable cavity:** a cavity that holds a steady beam. The g parameters tell if it is stable.
- **[Principal points and nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics)):** special places on the axis that let you treat a thick system as a thin lens.
- **[Abbe number](https://en.wikipedia.org/wiki/Abbe_number):** a number that tells how much the index of a glass changes with colour.
- **[Seidel sums](https://en.wikipedia.org/wiki/Optical_aberration):** five numbers that tell how large the main image errors (aberrations) of an optical surface are.
- **[Aberration](https://en.wikipedia.org/wiki/Optical_aberration):** an error that makes an image blurred or bent.
- **[Thin lens](https://en.wikipedia.org/wiki/Thin_lens):** a lens whose thickness is so small that it does not matter.
- **[Magnification](https://en.wikipedia.org/wiki/Magnification):** the image size divided by the object size. A negative value means the image is upside down.

## How the parts fit together

![Flow from part matrices to a system matrix, then to rays, key points and beams](../images/call-flow.svg)

- Start with a matrix for each part: `propagation`, `thin_lens`, `curved_mirror`, `curved_interface`, `grin_medium` and `thick_lens_matrix`.
- Join the parts with `system_matrix`. Use `compose` for two parts and `matrix_power` for a part that repeats.
- Feed the system matrix to `trace_ray` to follow one ray. Feed it to `cardinal_points` to find the key places, then to `system_image` for an image.
- For one thin lens, skip the matrices and call `thin_lens_image`.
- For a real ray at a large angle, use `real_refract` and `real_transfer` instead of the matrix.
- For a laser beam, start with `rayleigh_range`, `beam_radius`, `wavefront_curvature` and `divergence_half_angle`. Use the `_m2` versions for a real beam.
- Pass the system matrix to `transform_q` or `waist_after_system` to follow the beam. Use `mode_overlap` and `mode_matching_distances` to match two beams.
- For two mirrors, call `g_parameter` and `round_trip_stability` first. If the cavity is stable, call `cavity_waist` and `mirror_spot_radii`.
- For colour, use `abbe_number` and `partial_dispersion`, then `achromat_powers`. For image errors, use `thin_lens_seidel` or `system_seidel`.
- The `rayleigh_range_batch`, `divergence_half_angle_batch` and `batch_kernel` functions run the same calculation on many values at once.

## Ray matrices

### propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Inputs:** `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.

**Result:** A ray matrix.

**It fails when:** `distance` is NaN (not a number) or infinite.

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### thin_lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Inputs:** `focal_length`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.

**Result:** A ray matrix.

**It fails when:** `focal_length` is 0, NaN or infinite.

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### curved_mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Inputs:** `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.

**Result:** A ray matrix.

**It fails when:** `curvature` is NaN or infinite.

**Method:** The slope changes by minus two times the curvature times the height.

### curved_interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `index_before`: refractive index in front of the surface, above 0. `index_after`: refractive index behind the surface, above 0.

**Result:** A ray matrix.

**It fails when:** `curvature` is not finite, or an index is not finite or is not above 0.

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Inputs:** `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or the result is too large for the number type.

**Method:** The two matrices are multiplied, with `second` on the left.

### grin_medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Inputs:** `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite.

**Result:** A ray matrix.

**It fails when:** an input is not finite, or the result is too large for the number type.

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### matrix_power

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Inputs:** `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more.

**Result:** A ray matrix.

**It fails when:** an element of `m` is not finite, or a product is too large for the number type.

**Method:** The matrix is multiplied by itself `n` times.

### system_matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Inputs:** `elements`: a list of matrices in the order that the light meets them. Each element is finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or a product is too large for the number type.

**Method:** The matrices are multiplied in order, with the first part on the right.

### trace_ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Inputs:** `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in radians. Both are finite.

**Result:** A ray with the new height and slope.

**It fails when:** the matrix or the ray is not finite, or the result is too large for the number type.

**Method:** The matrix is multiplied by the height and slope of the ray.

### real_refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray after the surface.

**It fails when:** an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection).

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### real_transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Inputs:** `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray at the end of the gap.

**It fails when:** an input is not finite, or the result is too large for the number type.

**Method:** The height grows by the tangent of the slope times the distance.

### determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Inputs:** `m`: a matrix with finite elements.

**Result:** One number.

**It fails when:** an element is not finite, or the result is too large for the number type.

**Method:** The product of the two diagonal elements minus the product of the other two.

## Gaussian beams

### rayleigh_range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or the result is too large for the number type.

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### beam_radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Inputs:** `waist_radius`: radius at the waist, in your length unit. Finite and above 0. `rayleigh_range`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist.

**Result:** The beam radius at `z`, in your length unit.

**It fails when:** `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### wavefront_curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### gouy_phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### divergence_half_angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0.

**Method:** The wavelength divided by pi, the index and the waist radius.

### waist_from_beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Inputs:** `beam_radius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** A waist: its radius and its distance from the measured place.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result is too large.

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### rayleigh_range_m2

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

**Method:** The ideal Rayleigh range divided by `m2`.

### divergence_half_angle_m2

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

**Method:** The ideal half angle times `m2`.

### gouy_phase_hermite_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

**Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.

### gouy_phase_laguerre_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

**Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.

## Beams through systems

### transform_q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Inputs:** `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.

**Result:** The q parameter after the system.

**It fails when:** an element of `m` or a part of `q` is not finite, or the result has no finite value.

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### waist_after_system

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Inputs:** `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `index_in`: index before the system, above 0. `index_out`: index after the system, above 0.

**Result:** The new waist: its radius and its position.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result has no finite value.

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### mode_overlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Inputs:** `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit.

**It fails when:** `q1` or `q2` is not valid, or the result is too large.

**Method:** The overlap integral of two Gaussian beams in closed form.

### mode_matching_distances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Inputs:** `waist_in`: radius of the first waist, in your length unit. Above 0. `waist_out`: radius of the wanted waist, in the same unit. Above 0. `focal_length`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist.

**It fails when:** an input is not finite or is not above 0, or the focal length is too short for this pair of waists.

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

## Cavities

### g_parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature`: mirror curvature, in 1 per your length unit. Finite.

**Result:** The g number.

**It fails when:** `length` is not finite or not above 0, or `curvature` is not finite.

**Method:** One minus the length times the curvature.

### cavity_waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** A waist: its radius and its distance from the first mirror.

**It fails when:** an input is not valid, or the cavity is not stable and has no steady beam.

**Method:** The waist comes from the g numbers of the two mirrors.

### mirror_spot_radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** Two radii: on the first mirror and on the second mirror.

**It fails when:** an input is not valid, or the cavity is not stable.

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### gouy_phase_one_pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite.

**Result:** The phase, in radians.

**It fails when:** an input is not valid, or the cavity is not stable.

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

### round_trip_stability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** A number. The cavity is stable when its size is below 1.

**It fails when:** an element of `m` is not finite, or the result is too large.

**Method:** Half of the sum of A and D of the round trip matrix.

### round_trip_q

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The q parameter of the repeating beam, a complex number.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

**Method:** The q law is set equal to q, and the result is solved for q.

### round_trip_gouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The phase, in radians.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

**Method:** The arc cosine of half of the sum of A and D.

## Lenses

### thick_lens_matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, or an element of the result is too large.

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### thick_lens_focal_length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** The focal length, in your length unit.

**It fails when:** an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite.

**Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### thin_lens_image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `object_distance`: distance from the object to the lens, in the same unit. Finite.

**Result:** An image: its distance behind the lens and its magnification.

**It fails when:** an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity.

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### abbe_number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Inputs:** `index_d`: index at the yellow d line. Finite and above 0. `index_f`: index at the blue F line. Finite and above 0. `index_c`: index at the red C line. Finite and above 0, and not equal to `index_f`.

**Result:** The Abbe number. A high number means little colour spread.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### partial_dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Inputs:** `index_short`: index at the shorter wavelength. Finite and above 0. `index_long`: index at the longer wavelength. Finite and above 0. `index_f`: index at the F line. Finite and above 0. `index_c`: index at the C line. Finite and above 0, and not equal to `index_f`.

**Result:** The partial dispersion, a number without a unit.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### axial_colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0.

**Result:** The focus shift, in your length unit.

**It fails when:** an input is not finite or is 0, or the result is not finite.

**Method:** The focal length divided by the Abbe number.

### achromat_powers

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Inputs:** `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe_1`: Abbe number of the first glass. Finite and not 0. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** Two powers: one for each lens.

**It fails when:** an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite.

**Method:** The two powers add up to the total power, and their colour effects cancel.

### secondary_spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Inputs:** `focal_length`: focal length of the pair, in your length unit. Finite and not 0. `partial_1`: partial dispersion of the first glass. Finite. `abbe_1`: Abbe number of the first glass. Finite and not 0. `partial_2`: partial dispersion of the second glass. Finite. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** The focus shift that stays, in your length unit.

**It fails when:** an input is not valid, the two Abbe numbers are equal, or the result is not finite.

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

## Focal, principal and nodal points

### cardinal_points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Inputs:** `m`: the system matrix. All elements are finite. `index_in`: index in front of the system. Finite and above 0. `index_out`: index behind the system. Finite and above 0.

**Result:** The power and the places of the focal, principal and nodal points.

**It fails when:** an input is not valid, or the system has no power (an afocal system has no finite points).

**Method:** The points are read from the elements of the matrix and the two indices.

### system_image

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Inputs:** `m`: the system matrix, from the object plane to the image plane. All elements are finite. `object_distance`: distance from the front of the system to the object, in your length unit. Finite.

**Result:** An image: its distance and its magnification.

**It fails when:** an input is not finite, or the image is at infinity.

**Method:** The image is where the ray height after the system is 0 for any start slope.

### matrix_from_cardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Inputs:** `power`: the power of the system, in 1 per your length unit. Finite and not 0. `front_principal_point`: place of the front principal point, in your length unit. Finite. `back_principal_point`: place of the back principal point, in the same unit. Finite. `index_in`: index in front. Finite and above 0. `index_out`: index behind. Finite and above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, the power is 0, or a result is not finite.

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

## Seidel aberrations

### surface_seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Inputs:** `curvature`: curvature of the surface, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite.

**Result:** The five Seidel sums for the surface.

**It fails when:** an input is not finite, an index is not above 0, or a sum is not finite.

**Method:** The third-order formulas of Seidel for a spherical surface.

### system_seidel

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Inputs:** `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface.

**Result:** The five Seidel sums for the whole system.

**It fails when:** the lists have lengths that do not fit, an input is not valid, or a sum is not finite.

**Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

### stop_shift_seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Inputs:** `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite.

**Result:** The five Seidel sums for the new stop place.

**It fails when:** an input is not finite, or a result is not finite.

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### thin_lens_seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Inputs:** `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lens_index`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite.

**Result:** The five Seidel sums for the lens.

**It fails when:** an input is not valid, or a sum is not finite.

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### best_form_shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Inputs:** `lens_index`: index of the glass. Finite and above 1. `position`: the object position factor. Finite.

**Result:** The shape factor of the best lens.

**It fails when:** an input is not finite, `lens_index` is not above 1, or the result is not finite.

**Method:** The shape that sets the spherical sum to its smallest value.

## rayleigh_range_batch
**In plain words:** Find the Rayleigh range for each beam in a list.
**Availability:** Rust only. Equal-length slices return scalar values or errors; a length error leaves output unchanged.
## divergence_half_angle_batch
**In plain words:** Find the far-field half-angle for each beam in a list.
**Availability:** Rust only. Equal-length slices return scalar values or errors; a length error leaves output unchanged.
## batch_kernel
**In plain words:** Get the name of the method that runs the batch functions.
**Availability:** Rust only. The current method is `scalar`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
