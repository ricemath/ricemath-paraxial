# ricemath-paraxial

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

## In plain words

This library works out where light goes when it passes through lenses and mirrors.
It also works out how a laser beam grows and shrinks.

You give it plain numbers, such as distances and <abbr title="Distance from a principal plane to the focus of parallel rays in the same surrounding medium.">[focal lengths](https://en.wikipedia.org/wiki/Focal_length)</abbr>. It gives back numbers.
It handles light that stays close to a straight line, the <abbr title="Light rays that stay close to the main line of the system and make only small angles with it.">[paraxial](https://en.wikipedia.org/wiki/Paraxial_approximation)</abbr> case.

### What you can do with it

- Find where a lens makes an image and how large it is: [`thin_lens_image`](#thin_lens_image).
- Join lenses and gaps into one system and follow a <abbr title="A line representing the direction of light, described here by height and slope.">[ray](https://en.wikipedia.org/wiki/Ray_(optics))</abbr> through it: [`system_matrix`](#system_matrix) and [`trace_ray`](#trace_ray).
- Find how long a laser focus stays narrow: [`rayleigh_range`](#rayleigh_range).
- Find the beam size at a given distance from the focus: [`beam_radius`](#beam_radius).
- Check if two mirrors can hold a steady beam: [`round_trip_stability`](#round_trip_stability).
- Find the focal points of a thick lens or a lens system: [`cardinal_points`](#cardinal_points).
- Rate the main image errors of a lens: [`system_seidel`](#system_seidel).

### Who uses it

- Camera and telescope designers place lenses so that the image is sharp.
- Laser engineers shape a beam and match it to a <abbr title="An optical path in which mirrors send light through repeated passes.">[cavity](https://en.wikipedia.org/wiki/Optical_cavity)</abbr> or a fibre.
- Lab teams plan a bench set-up with lenses and mirrors.
- Students check their hand work in optics courses.

### Main topics

- <abbr title="Four numbers A, B, C and D that transform ray height and slope.">[Ray matrices](#ray-matrices)</abbr>: small tables of numbers that describe each lens, mirror and gap. [Read more](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis).
- <abbr title="A beam with a Gaussian transverse intensity profile.">[Gaussian beams](#gaussian-beams)</abbr>: the size, spread and <abbr title="Position within a repeating wave cycle, expressed as an angle.">[phase](https://en.wikipedia.org/wiki/Phase_(waves))</abbr> of a laser beam. [Read more](https://en.wikipedia.org/wiki/Gaussian_beam).
- [Beams through systems](#beams-through-systems): how a laser beam changes after lenses, and how to match two beams. [Read more](https://en.wikipedia.org/wiki/Complex_beam_parameter).
- [Cavities](#cavities): when two mirrors hold a steady beam, and how wide it is on the mirrors. [Read more](https://en.wikipedia.org/wiki/Optical_cavity).
- [Lenses](#lenses): thick lens matrices, image position, and colour errors. [Read more](https://en.wikipedia.org/wiki/Lens_(optics)).
- [Focal, principal and nodal points](#focal-principal-and-nodal-points): the key places that act like a <abbr title="Lens model that neglects the axial separation of its two faces.">[thin lens](https://en.wikipedia.org/wiki/Thin_lens)</abbr> for a thick system. [Read more](https://en.wikipedia.org/wiki/Cardinal_point_(optics)).
- <abbr title="Five third-order coefficients for the main monochromatic image errors.">[Seidel aberrations](#seidel-aberrations)</abbr>: five numbers that rate the main image errors. [Read more](https://en.wikipedia.org/wiki/Optical_aberration).

### A short worked example

A lens has a focal length of 0.1 metres. An object stands 0.2 metres in front of it.
Call `thin_lens_image(0.1, 0.2)`. The image forms 0.2 metres behind the lens, with <abbr title="Signed ratio of image size to object size; a negative sign indicates inversion.">[magnification](https://en.wikipedia.org/wiki/Magnification)</abbr> -1.
The image is as big as the object and upside down.
Check: 1/0.1 - 1/0.2 = 5, so the image distance is 1/5 = 0.2 metres.

## Reading the descriptions

The <abbr title="Reference line through the centres of a centered optical system.">[optical axis](https://en.wikipedia.org/wiki/Optical_axis)</abbr> is the reference line for ray heights.
A <abbr title="Direction coordinate: a small angle for paraxial rays, or its tangent for exact rays.">[slope](https://en.wikipedia.org/wiki/Slope)</abbr> describes a ray's direction relative to that line.
A ray matrix stores four entries, named A, B, C and D, that transform height and slope.
An <abbr title="Matrix that leaves every input vector unchanged.">[identity matrix](https://en.wikipedia.org/wiki/Identity_matrix)</abbr> leaves both coordinates unchanged.
<abbr title="Focusing strength; in this matrix convention it is minus output index times C.">[Optical power](https://en.wikipedia.org/wiki/Optical_power)</abbr> measures focusing strength and has units of inverse length.
A <abbr title="A representable number that is neither infinity nor NaN.">[finite number](https://en.wikipedia.org/wiki/Floating-point_arithmetic)</abbr> is neither <abbr title="Not a number: a floating-point marker for an undefined numerical value.">[NaN](https://en.wikipedia.org/wiki/NaN)</abbr> nor infinity; NaN means not a number.
<abbr title="A numerical result exceeds the largest magnitude the number type can represent.">[Overflow](https://en.wikipedia.org/wiki/Floating-point_arithmetic)</abbr> means a calculation exceeds the largest representable magnitude.

A Gaussian beam has a <abbr title="Narrowest plane of a beam; a waist value also includes its radius and position.">[waist](https://en.wikipedia.org/wiki/Gaussian_beam)</abbr> where its <abbr title="Radius at which intensity is 1/e^2 of its axial value.">[beam radius](https://en.wikipedia.org/wiki/Gaussian_beam)</abbr> is smallest.
Its <abbr title="Distance between consecutive wave crests; vacuum wavelength unless stated otherwise.">[wavelength](https://en.wikipedia.org/wiki/Wavelength)</abbr> and <abbr title="Ratio of light speed in vacuum to its phase speed in a medium.">[refractive index](https://en.wikipedia.org/wiki/Refractive_index)</abbr> set the <abbr title="Distance from an ideal Gaussian waist at which the beam area doubles.">[Rayleigh range](https://en.wikipedia.org/wiki/Rayleigh_length)</abbr> and <abbr title="Angular spread of a beam far from its waist.">[divergence](https://en.wikipedia.org/wiki/Beam_divergence)</abbr>.
<abbr title="Reciprocal radius of a surface of equal optical phase.">[Wavefront curvature](https://en.wikipedia.org/wiki/Wavefront)</abbr> describes how surfaces of equal phase bend.
Phase describes the position within a wave's repeating cycle.
The <abbr title="Extra longitudinal phase shift associated with passage through a beam waist.">[Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase)</abbr> is an extra phase near the waist.
The <abbr title="Complex length whose real part gives distance from the waist and whose positive imaginary part gives Rayleigh range.">[q parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter)</abbr> is a <abbr title="A number with a real component and an imaginary component multiplying the square root of minus one.">[complex number](https://en.wikipedia.org/wiki/Complex_number)</abbr> with <abbr title="The two real-valued coordinates of a complex number.">[real and imaginary parts](https://en.wikipedia.org/wiki/Complex_number)</abbr> that describes a beam.
<abbr title="Beam quality factor of at least 1; 1 describes an ideal Gaussian beam.">[M squared (M2)](https://en.wikipedia.org/wiki/M_squared)</abbr> measures departure from an ideal Gaussian beam.

A <abbr title="A cavity that supports a confined repeating paraxial beam mode.">[stable cavity](https://en.wikipedia.org/wiki/Optical_cavity)</abbr> supports a beam that repeats on each <abbr title="A complete optical path back to the starting plane and propagation direction.">round trip</abbr>.
<abbr title="Principal points locate equivalent focusing planes; nodal points preserve a ray angle between the two media.">[Principal points and nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics))</abbr> summarize a system's focusing and angular behavior.
An <abbr title="Ratio of index minus 1 at a reference line to the index difference across two other lines.">[Abbe number](https://en.wikipedia.org/wiki/Abbe_number)</abbr> describes a glass's colour spread, while <abbr title="Five third-order coefficients for spherical aberration, coma, astigmatism, Petzval curvature and distortion.">[Seidel sums](https://en.wikipedia.org/wiki/Optical_aberration)</abbr> describe five <abbr title="Departure of an optical image from ideal first-order imaging.">[aberrations](https://en.wikipedia.org/wiki/Optical_aberration)</abbr>.
An <abbr title="Opening that limits the cone of rays accepted from an object point.">[aperture stop](https://en.wikipedia.org/wiki/Aperture)</abbr> limits the light accepted by a system.
A <abbr title="Ray from an axial object point through the edge of the aperture stop.">[marginal ray](https://en.wikipedia.org/wiki/Ray_(optics))</abbr> reaches the edge of that stop from an axial object point.
A <abbr title="Ray from an object point through the centre of the aperture stop.">[chief ray](https://en.wikipedia.org/wiki/Ray_(optics))</abbr> passes through the stop centre.
A <abbr title="Two lenses used as one optical group.">[doublet](https://en.wikipedia.org/wiki/Doublet_(lens))</abbr> is a pair of lenses used together.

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
- Ada: the cavity and round-trip functions (`g_parameter`, `cavity_waist`, `mirror_spot_radii`, `gouy_phase_one_pass`, `round_trip_stability`, `round_trip_q`, `round_trip_gouy`) are in the package `Ricemath_Paraxial.Cavity`; see [the Ada page](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md#cavities-and-round-trips). They have no uncertain forms in Ada yet.
- For colour, use `abbe_number` and `partial_dispersion`, then `achromat_powers`. For image errors, use `thin_lens_seidel` or `system_seidel`.
- The `rayleigh_range_batch`, `divergence_half_angle_batch` and `batch_kernel` functions run the same calculation on many values at once.

## Ray matrices

### propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**More detail:** The [ray transfer matrix](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) has <abbr title="The entries A and D, which run from the top-left to the bottom-right of a two by two matrix.">diagonal entries</abbr> 1 and a gap distance in entry B.
It adds distance times slope to the height without changing the slope.
A zero distance gives the identity matrix, which leaves a ray unchanged.

**How it fits:** Build each gap with this call, then join it to a lens with [`compose`](#compose).
Pass the combined matrix to [`trace_ray`](#trace_ray).

**Inputs:** `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.

**Result:** A ray matrix.

**It fails when:** `distance` is NaN (not a number) or infinite.

**Method:** The height grows by the slope times the distance, and the slope stays the same.

**Sources:** How it works: docs/methods/matrix.md#propagation. Sources: none named.

### thin_lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**More detail:** The [thin-lens approximation](https://en.wikipedia.org/wiki/Thin_lens) places all bending at one plane.
Entry C is minus one divided by the focal length.
A positive focal length bends parallel rays toward the axis.
A <abbr title="One divided by a number.">[reciprocal](https://en.wikipedia.org/wiki/Multiplicative_inverse)</abbr> that exceeds the number type gives an error.

**How it fits:** Use [`thin_lens_image`](#thin_lens_image) for image distance alone.
Use [`thick_lens_matrix`](#thick_lens_matrix) when the separation of the two faces matters.

**Inputs:** `focal_length`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.

**Result:** A ray matrix.

**It fails when:** `focal_length` is 0, NaN or infinite.

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

**Sources:** How it works: docs/methods/matrix.md#thin_lens. Sources: none named.

### curved_mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**More detail:** The [mirror matrix](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) keeps the ray height and changes its slope by minus twice <abbr title="Reciprocal radius, with its sign set by the optical convention.">[curvature](https://en.wikipedia.org/wiki/Curvature)</abbr> times height.
The <abbr title="A drawing convention that lets reflected light continue forward along an extended axis.">unfolded convention</abbr> continues the axis through the mirror instead of reversing the drawing.
Zero curvature gives an identity matrix.
Doubling a very large curvature can exceed the number type.

**How it fits:** Join mirrors and gaps with [`system_matrix`](#system_matrix).
For a two-mirror beam size, use [`cavity_waist`](#cavity_waist).

**Inputs:** `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.

**Result:** A ray matrix.

**It fails when:** `curvature` is NaN or infinite.

**Method:** The slope changes by minus two times the curvature times the height.

**Sources:** How it works: docs/methods/matrix.md#curved_mirror. Sources: none named.

### curved_interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**More detail:** The small-angle form of <abbr title="Refraction relates the sines of the incidence and transmission angles through the two refractive indices.">[Snell's law](https://en.wikipedia.org/wiki/Snell%27s_law)</abbr> gives the transmitted slope.
Entry D is the index before divided by the index after.
Entry C also includes the index difference and surface curvature.
A flat surface still changes slope when the indices differ.
Non-finite computed entries give an error.

**How it fits:** Use this for each lens face and [`propagation`](#propagation) for each gap.
Choose [`real_refract`](#real_refract) for exact angles at a spherical surface.

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `index_before`: refractive index in front of the surface, above 0. `index_after`: refractive index behind the surface, above 0.

**Result:** A ray matrix.

**It fails when:** `curvature` is not finite, or an index is not finite or is not above 0.

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

**Sources:** How it works: docs/methods/matrix.md#curved_interface. Sources: none named.

### compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**More detail:** <abbr title="A rule for combining linear transformations by summing products of matrix entries.">[Matrix multiplication](https://en.wikipedia.org/wiki/Matrix_multiplication)</abbr> combines two ray transformations without tracing a particular ray.
The matrix met second multiplies the matrix met first on the left.
Reversing the arguments generally changes the result.
Every returned entry must remain finite.

**How it fits:** Use [`system_matrix`](#system_matrix) for a list of parts.
Use [`matrix_power`](#matrix_power) when the same combined part repeats.

**Inputs:** `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or the result is too large for the number type.

**Method:** The two matrices are multiplied, with `second` on the left.

**Sources:** How it works: docs/methods/matrix.md#compose. Sources: none named.

### grin_medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**More detail:** A <abbr title="A material whose refractive index varies with position.">[gradient-index medium](https://en.wikipedia.org/wiki/Gradient-index_optics)</abbr> bends paraxial rays continuously inside the material.
Sine and cosine describe the ray oscillation through the rod.
The gradient must be nonnegative, and zero gradient reduces to free propagation.
For gradient times length below 1e-4 in magnitude, the code replaces sine divided by its argument with 1 minus the argument squared divided by 6.

**How it fits:** Combine the rod with other parts using [`system_matrix`](#system_matrix).
Compare its zero-gradient limit with [`propagation`](#propagation).

**Inputs:** `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite.

**Result:** A ray matrix.

**It fails when:** an input is not finite, or the result is too large for the number type.

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

**Sources:** How it works: docs/methods/matrix.md#grin_medium. Sources: none named.

### matrix_power

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**More detail:** <abbr title="Compute a power using repeated squaring and selected products according to the exponent’s binary digits.">[Exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring)</abbr> builds the repeated matrix with a number of products that grows with the number of <abbr title="Digits in a base-two number, each of which is 0 or 1.">[binary digits](https://en.wikipedia.org/wiki/Binary_number)</abbr> in n.
A power of 0 gives the identity matrix.
A power of 1 returns the input matrix.
Each computed product must have finite entries.

**How it fits:** Build one period with [`system_matrix`](#system_matrix), then repeat it here.
Pass the result to [`trace_ray`](#trace_ray) or [`transform_q`](#transform_q).

**Inputs:** `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more.

**Result:** A ray matrix.

**It fails when:** an element of `m` is not finite, or a product is too large for the number type.

**Method:** The matrix is multiplied by itself `n` times.

**Sources:** How it works: docs/methods/matrix.md#matrix_power. Sources: none named.

### system_matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**More detail:** Repeated [matrix multiplication](https://en.wikipedia.org/wiki/Matrix_multiplication) makes one transformation for the complete path.
The first part appears on the right because it acts on the ray first.
An empty list gives the identity matrix.
The returned entries must be finite.

**How it fits:** Create parts with [`propagation`](#propagation), [`thin_lens`](#thin_lens) or [`curved_interface`](#curved_interface).
Use the result with [`trace_ray`](#trace_ray), [`cardinal_points`](#cardinal_points) or [`transform_q`](#transform_q).

**Inputs:** `elements`: a list of matrices in the order that the light meets them. Each element is finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or a product is too large for the number type.

**Method:** The matrices are multiplied in order, with the first part on the right.

**Sources:** How it works: docs/methods/matrix.md#system_matrix. Sources: none named.

### trace_ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**More detail:** A <abbr title="Multiply each matrix row by the input coordinates and sum to get one output coordinate.">[matrix-vector product](https://en.wikipedia.org/wiki/Matrix_multiplication)</abbr> gives height A times height plus B times slope, and slope C times height plus D times slope.
The slope belongs to the current medium rather than being multiplied by its index.
These are paraxial relations, so the ray angle must be small for physical accuracy.
Both output coordinates must remain finite.

**How it fits:** Build the matrix with [`system_matrix`](#system_matrix) first.
Use [`real_transfer`](#real_transfer) and [`real_refract`](#real_refract) when tracing exact ray angles.

**Inputs:** `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in <abbr title="Angle unit for which a half turn is pi.">[radians](https://en.wikipedia.org/wiki/Radian)</abbr>. Both are finite.

**Result:** A ray with the new height and slope.

**It fails when:** the matrix or the ray is not finite, or the result is too large for the number type.

**Method:** The matrix is multiplied by the height and slope of the ray.

**Sources:** How it works: docs/methods/matrix.md#trace_ray. Sources: none named.

### real_refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**More detail:** [Snell's law](https://en.wikipedia.org/wiki/Snell%27s_law) bends the ray after the code finds its intersection with the near side of the sphere.
The input height and returned height refer to the surface vertex plane, which is the plane through its axial tip.
The slope is the tangent of the angle, not the angle itself.
The call rejects rays that miss the near surface, undergo <abbr title="No propagating transmitted ray exists because the incidence angle exceeds the critical angle.">[total internal reflection](https://en.wikipedia.org/wiki/Total_internal_reflection)</abbr> or fail to travel forward.

**How it fits:** Alternate this call with [`real_transfer`](#real_transfer) between surfaces.
Compare small-angle results with [`curved_interface`](#curved_interface) followed by [`trace_ray`](#trace_ray).

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray after the surface.

**It fails when:** an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection).

**Method:** Snell's law is applied to the true angle of the ray with the surface.

**Sources:** How it works: docs/methods/matrix.md#real_refract. Sources: none named.

### real_transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**More detail:** Straight-line [ray tracing](https://en.wikipedia.org/wiki/Ray_tracing_(physics)) adds distance times the stored tangent to the height.
It keeps that tangent unchanged.
Negative distance traces backward.
The same arithmetic as paraxial propagation is exact here because the slope stores the tangent.

**How it fits:** Use this between successive calls to [`real_refract`](#real_refract).
For small-angle system calculations, combine [`propagation`](#propagation) and [`trace_ray`](#trace_ray).

**Inputs:** `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray at the end of the gap.

**It fails when:** an input is not finite, or the result is too large for the number type.

**Method:** The height grows by the tangent of the slope times the distance.

**Sources:** How it works: docs/methods/matrix.md#real_transfer. Sources: none named.

### determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**More detail:** The <abbr title="For a two by two matrix, A times D minus B times C.">[determinant](https://en.wikipedia.org/wiki/Determinant)</abbr> is A times D minus B times C.
For a physical ray matrix in this slope convention, it equals the input index divided by the output index.
It is 1 when both end media have the same index.
Large products can exceed the number type even when the input entries are finite.

**How it fits:** Check a matrix from [`system_matrix`](#system_matrix) with this call. [`cardinal_points`](#cardinal_points) uses the same index convention.

**Inputs:** `m`: a matrix with finite elements.

**Result:** One number.

**It fails when:** an element is not finite, or the result is too large for the number type.

**Method:** The product of the two diagonal elements minus the product of the other two.

**Sources:** How it works: docs/methods/matrix.md#determinant. Sources: none named.

## Gaussian beams

### rayleigh_range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**More detail:** The [Gaussian-beam relation](https://en.wikipedia.org/wiki/Gaussian_beam) gives pi times index times waist radius squared divided by vacuum wavelength.
Doubling the waist radius makes this distance four times as large.
At this distance the beam area is twice its waist area.
The code groups products and a ratio instead of first squaring the radius, but the result must still be representable.

**How it fits:** Pass the result to [`beam_radius`](#beam_radius), [`wavefront_curvature`](#wavefront_curvature) or [`gouy_phase`](#gouy_phase).
Choose [`rayleigh_range_m2`](#rayleigh_range_m2) for a measured M squared value above 1.

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or the result is too large for the number type.

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

**Sources:** How it works: docs/methods/gaussian.md#rayleigh_range. Sources: none named.

### beam_radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**More detail:** The [Gaussian-beam width law](https://en.wikipedia.org/wiki/Gaussian_beam) multiplies the waist radius by the square root of 1 plus the squared distance-to-range ratio.
The radius is the same at equal distances on either side of the waist.
The code uses <abbr title="A scaled calculation of the square root of a sum of two squares.">[hypot](https://en.wikipedia.org/wiki/Hypot)</abbr>, which computes a square root of a sum of squares without forming those squares directly.
This avoids overflow from squaring a large but finite ratio.

**How it fits:** Get the range from [`rayleigh_range`](#rayleigh_range) first.
Use [`waist_from_beam`](#waist_from_beam) to recover a waist from a radius and curvature measurement.

**Inputs:** `waist_radius`: radius at the waist, in your length unit. Finite and above 0. `rayleigh_range`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist.

**Result:** The beam radius at `z`, in your length unit.

**It fails when:** `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

**Sources:** How it works: docs/methods/gaussian.md#beam_radius. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### wavefront_curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**More detail:** The [Gaussian-beam wavefront](https://en.wikipedia.org/wiki/Gaussian_beam) has curvature z divided by z squared plus the Rayleigh range squared.
Curvature changes sign across the waist and is zero at the waist.
The code uses hypot and two divisions to avoid directly forming either square.
The result describes bending, rather than the radius of the wavefront.

**How it fits:** Use [`beam_radius`](#beam_radius) for the radius at the same plane.
Give both measurements to [`waist_from_beam`](#waist_from_beam) for the reverse calculation.

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

**Sources:** How it works: docs/methods/gaussian.md#wavefront_curvature. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### gouy_phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**More detail:** The [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) is the arctangent of distance divided by Rayleigh range.
It is zero at the waist and changes sign across it.
The implementation uses <abbr title="Two-argument arctangent that preserves quadrant information without first dividing the arguments.">[atan2](https://en.wikipedia.org/wiki/Atan2)</abbr>, a two-argument arctangent, so it need not form a potentially large ratio.
Finite distance and positive finite range give a phase between minus pi/2 and pi/2.

**How it fits:** Use [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) or [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) for higher spatial modes.
For mirror-to-mirror phase, use [`gouy_phase_one_pass`](#gouy_phase_one_pass).

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

**Method:** The arc tangent of `z` divided by the Rayleigh range.

**Sources:** How it works: docs/methods/gaussian.md#gouy_phase. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### divergence_half_angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**More detail:** The [Gaussian-beam divergence law](https://en.wikipedia.org/wiki/Gaussian_beam) divides vacuum wavelength by pi times index times waist radius.
A smaller waist gives a larger far-field half-angle.
The output is an angle from the axis to the beam edge rather than the full cone angle.
The paraxial model is physically appropriate only when this angle is small.

**How it fits:** Use [`beam_radius`](#beam_radius) when the observation plane is not far from the waist.
Choose [`divergence_half_angle_m2`](#divergence_half_angle_m2) for a nonideal beam.

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0.

**Method:** The wavelength divided by pi, the index and the waist radius.

**Sources:** How it works: docs/methods/gaussian.md#divergence_half_angle. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### waist_from_beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**More detail:** The [complex beam parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter) combines the measured radius and wavefront curvature.
Inverting it gives the waist displacement and Rayleigh range.
The code uses hypot to avoid directly squaring large curvature terms.
Zero curvature places the waist at the measurement plane.
A negative returned position places the waist before that plane.

**How it fits:** Get the forward measurements with [`beam_radius`](#beam_radius) and [`wavefront_curvature`](#wavefront_curvature).
Pass the recovered waist to [`waist_after_system`](#waist_after_system).

**Inputs:** `beam_radius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** A waist: its radius and its distance from the measured place.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result is too large.

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

**Sources:** How it works: docs/methods/gaussian.md#waist_from_beam. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### rayleigh_range_m2

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**More detail:** The [M squared model](https://en.wikipedia.org/wiki/M_squared) divides the ideal Rayleigh range by the beam quality factor.
A larger factor makes the beam expand over a shorter distance for the same waist.
A factor of 1 gives the ideal relation.
The code rejects factors below 1 and non-finite computed results.

**How it fits:** Use [`rayleigh_range`](#rayleigh_range) for an ideal beam.
Pair this range with [`beam_radius`](#beam_radius) and compare the far-field spread with [`divergence_half_angle_m2`](#divergence_half_angle_m2).

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

**Method:** The ideal Rayleigh range divided by `m2`.

**Sources:** How it works: docs/methods/gaussian.md#rayleigh_range_m2. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### divergence_half_angle_m2

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**More detail:** The [M squared model](https://en.wikipedia.org/wiki/M_squared) multiplies the ideal half-angle by the quality factor.
A factor of 1 gives the ideal beam result.
Factors below 1 are invalid.
The returned angle still needs to be small for the paraxial model to apply.

**How it fits:** Use [`rayleigh_range_m2`](#rayleigh_range_m2) for the corresponding propagation distance.
Use [`divergence_half_angle`](#divergence_half_angle) when no beam quality correction is needed.

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

**Method:** The ideal half angle times `m2`.

**Sources:** How it works: docs/methods/gaussian.md#divergence_half_angle_m2. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### gouy_phase_hermite_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**More detail:** A <abbr title="A Gaussian spatial beam mode indexed by two nonnegative integers along perpendicular transverse axes.">[Hermite–Gaussian mode](https://en.wikipedia.org/wiki/Gaussian_beam)</abbr> describes a beam pattern with two transverse mode numbers.
Its Gouy phase is the basic phase multiplied by m plus n plus 1.
Both mode numbers are nonnegative integers.
The code forms their sum in a wider floating type to avoid integer overflow before conversion to the result type.

**How it fits:** Use [`gouy_phase`](#gouy_phase) for the basic mode.
Choose [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) for modes described by rings and angular structure.

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

**Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.

**Sources:** How it works: docs/methods/gaussian.md#gouy_phase_hermite_gauss. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### gouy_phase_laguerre_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**More detail:** A <abbr title="A Gaussian spatial beam mode indexed by radial and angular integers in cylindrical coordinates.">[Laguerre–Gaussian mode](https://en.wikipedia.org/wiki/Gaussian_beam)</abbr> describes a beam pattern by a radial number and an angular number.
Its phase multiplier is twice p plus the absolute value of l plus 1.
Changing the sign of l leaves this phase unchanged.
The code takes the unsigned absolute value before conversion, including for the most negative integer.

**How it fits:** Use [`gouy_phase`](#gouy_phase) for the basic beam.
Choose [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) for modes described along two transverse axes.

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

**Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.

**Sources:** How it works: docs/methods/gaussian.md#gouy_phase_laguerre_gauss. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### hermite_gauss_amplitude

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**More detail:** The field is scaled so that the total power over a plane is 1. The field has the factor exp(-i k z) with the plane wave left out, so the Gouy phase is plus and the curvature phase is minus, as in the other functions of the crate. The sum of the polynomials runs on scaled functions, so orders up to 10000 do not overflow.

**How it fits:** Use [`hermite_gauss_intensity`](#hermite_gauss_intensity) when you need only the brightness. Choose [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude) for modes with rings, and [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) for the phase alone.

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The Hermite-Gauss equation of the Wikipedia article "Gaussian beam", with a recurrence on the scaled polynomials.

**Example:**

```rust
use ricemath_paraxial::modes::hermite_gauss_amplitude;
let (re, im) = hermite_gauss_amplitude(1, 0, 0.0005_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
assert!(re.is_finite() && im.abs() < 1e-9 * re.abs());
```

**Availability:** Rust only. Also in Go, Ada, JavaScript, Excel, C and the C-library languages.

**Sources:** How it works: docs/methods/modes.md#hermite_gauss_amplitude. Sources: none named.

### hermite_gauss_intensity

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**More detail:** It is the square of the size of [`hermite_gauss_amplitude`](#hermite_gauss_amplitude), with no phase. The field is scaled so that the intensity over a whole plane adds up to 1.

**How it fits:** Use [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) when you need the phase too.

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The square of the size of the field.

**Example:**

```rust
use ricemath_paraxial::modes::hermite_gauss_intensity;
let i = hermite_gauss_intensity(0, 0, 0.0_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
assert!((i - 2.0 / core::f64::consts::PI / 1e-6).abs() < 1e-9 * i);
```

**Availability:** Rust only. Also in Go, Ada, JavaScript, Excel, C and the C-library languages.

**Sources:** How it works: docs/methods/modes.md#hermite_gauss_intensity. Sources: none named.

### laguerre_gauss_amplitude

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**More detail:** The field is scaled so that the total power over a plane is 1. The field has the factor exp(-i k z) with the plane wave left out, so the Gouy phase is plus and the curvature phase is minus, as in the other functions of the crate. With `p` and `l` both 0 it is the same field as [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) with orders 0.

**How it fits:** Use [`laguerre_gauss_intensity`](#laguerre_gauss_intensity) when you need only the brightness. Choose [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) for modes along two axes, and [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) for the phase alone.

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The Laguerre-Gauss equation of the Wikipedia article "Gaussian beam", with a recurrence on the scaled polynomials.

**Example:**

```rust
use ricemath_paraxial::modes::laguerre_gauss_amplitude;
let (re, im) = laguerre_gauss_amplitude(1, 2, 0.0005_f64, 0.3, 0.0, 1e-3, 1e-6, 1.0).unwrap();
assert!(re.is_finite() && im.is_finite());
```

**Availability:** Rust only. Also in Go, Ada, JavaScript, Excel, C and the C-library languages.

**Sources:** How it works: docs/methods/modes.md#laguerre_gauss_amplitude. Sources: none named.

### laguerre_gauss_intensity

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**More detail:** It is the square of the size of [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude), with no phase. The field is scaled so that the intensity over a whole plane adds up to 1.

**How it fits:** Use [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude) when you need the phase too.

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The square of the size of the field.

**Example:**

```rust
use ricemath_paraxial::modes::laguerre_gauss_intensity;
let i = laguerre_gauss_intensity(0, 0, 0.0_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
assert!((i - 2.0 / core::f64::consts::PI / 1e-6).abs() < 1e-9 * i);
```

**Availability:** Rust only. Also in Go, Ada, JavaScript, Excel, C and the C-library languages.

**Sources:** How it works: docs/methods/modes.md#laguerre_gauss_intensity. Sources: none named.

### elliptical_gauss_amplitude

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**More detail:** The field is the product of two one-axis factors. Each has its own waist and focus position and half of the Gouy phase. The total power is 1. The field has the factor exp(-i k z) with the plane wave left out, so the Gouy phase is plus and the curvature phase is minus, as in the other functions of the crate.

**How it fits:** Use [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) with orders 0 for a round beam. Choose [`rayleigh_range`](#rayleigh_range) to find the length scale of each axis.

**Inputs:** `x`, `y`: transverse offsets, finite. `z`: distance on the beam axis, finite. `waist_x`, `waist_y`: waist radii, above 0. `z0_x`, `z0_y`: focus positions, finite. `wavelength`, `index`: above 0 and finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The product of the two one-axis Gaussian factors.

**Example:**

```rust
use ricemath_paraxial::modes::elliptical_gauss_amplitude;
let (re, im) = elliptical_gauss_amplitude(0.0_f64, 0.0, 0.0, 1e-3, 2e-3, 0.0, 0.0, 1e-6, 1.0).unwrap();
assert!(re > 0.0 && im.abs() < 1e-12 * re);
```

**Availability:** Rust only. Also in Go, Ada, JavaScript, Excel, C and the C-library languages.

**Sources:** How it works: docs/methods/modes.md#elliptical_gauss_amplitude. Sources: none named.

## Beams through systems

### transform_q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**More detail:** The [ABCD law for a Gaussian beam](https://en.wikipedia.org/wiki/Complex_beam_parameter) applies the ratio (A q + B) divided by (C q + D).
The input imaginary part must be positive. <abbr title="Complex division that branches on the larger denominator component to avoid unnecessary squared terms.">[Smith's complex division](https://en.wikipedia.org/wiki/Complex_number)</abbr> selects a ratio from the larger denominator component to avoid directly squaring both components.
A zero denominator or non-finite result gives an error.

**How it fits:** Build the optical path with [`system_matrix`](#system_matrix) first.
Use [`waist_after_system`](#waist_after_system) if you want a waist instead of a complex parameter.

**Inputs:** `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.

**Result:** The q parameter after the system.

**It fails when:** an element of `m` or a part of `q` is not finite, or the result has no finite value.

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

**Sources:** How it works: docs/methods/beam.md#transform_q. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### waist_after_system

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**More detail:** The [complex beam parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter) at the input plane has real part minus the waist position and imaginary part equal to its Rayleigh range.
The code applies the ABCD law and converts the result back to a waist.
The output radius uses the output index and vacuum wavelength.
The output imaginary part must remain positive and representable.

**How it fits:** This call combines [`rayleigh_range`](#rayleigh_range) and the calculation used by [`transform_q`](#transform_q).
Use [`mode_overlap`](#mode_overlap) to compare the outgoing beam with a target beam.

**Inputs:** `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `index_in`: index before the system, above 0. `index_out`: index after the system, above 0.

**Result:** The new waist: its radius and its position.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result has no finite value.

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

**Sources:** How it works: docs/methods/beam.md#waist_after_system. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### mode_overlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**More detail:** The <abbr title="An integral of one field times the complex conjugate of another, used to compare spatial modes.">[overlap integral](https://en.wikipedia.org/wiki/Inner_product_space)</abbr> measures how much optical power two aligned ideal Gaussian modes share.
It compares both waist displacement and Rayleigh range through their q parameters.
The calculation scales the components before using hypot to reduce overflow.
It caps the result at 1 to remove a possible upward rounding error.
This model assumes the beams share an axis, wavelength and medium.

**How it fits:** Use [`transform_q`](#transform_q) to bring both beams to the same plane first.
Use [`mode_matching_distances`](#mode_matching_distances) to place a lens for a desired waist.

**Inputs:** `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit.

**It fails when:** `q1` or `q2` is not valid, or the result is too large.

**Method:** The overlap integral of two Gaussian beams in closed form.

**Sources:** How it works: docs/methods/beam.md#mode_overlap. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### mode_matching_distances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**More detail:** [Gaussian-beam mode matching](https://en.wikipedia.org/wiki/Gaussian_beam) requires the lens to produce the requested output waist.
The threshold focal length is pi times index times the two waist radii divided by vacuum wavelength.
The code returns the solution with the positive square-root contribution to both distances.
At the threshold both distances equal the focal length.
A shorter focal length gives no solution in this branch.

**How it fits:** Check the returned placement with [`waist_after_system`](#waist_after_system).
Use [`mode_overlap`](#mode_overlap) to measure the match after changing a distance.

**Inputs:** `waist_in`: radius of the first waist, in your length unit. Above 0. `waist_out`: radius of the wanted waist, in the same unit. Above 0. `focal_length`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist.

**It fails when:** an input is not finite or is not above 0, or the focal length is too short for this pair of waists.

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

**Sources:** How it works: docs/methods/beam.md#mode_matching_distances. Sources: Laser Beams and Resonators (not read); Lasers (not read).

## Cavities

### g_parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**More detail:** The [optical-cavity g parameter](https://en.wikipedia.org/wiki/Optical_cavity) is 1 minus cavity length times mirror curvature.
A flat mirror has g equal to 1.
This single number describes one mirror relative to the chosen cavity length.
It does not establish stability on its own.

**How it fits:** Calculate one g for each mirror before using [`cavity_waist`](#cavity_waist).
Use [`round_trip_stability`](#round_trip_stability) for a complete round-trip matrix.

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature`: mirror curvature, in 1 per your length unit. Finite.

**Result:** The g number.

**It fails when:** `length` is not finite or not above 0, or `curvature` is not finite.

**Method:** One minus the length times the curvature.

**Sources:** How it works: docs/methods/cavity.md#g_parameter. Sources: none named.

### cavity_waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**More detail:** The [two-mirror resonator](https://en.wikipedia.org/wiki/Optical_cavity) selects a Gaussian beam that repeats after reflection.
The normal stability range is 0 < g1 g2 < 1.
The code also accepts the symmetric <abbr title="Two-mirror geometry in which both mirror radii equal their separation.">[confocal](https://en.wikipedia.org/wiki/Optical_cavity)</abbr> limit g1 = g2 = 0 and places its waist at L/2.
It evaluates 1 minus g1 g2 from length-curvature products to reduce cancellation near flat mirrors.
The wavelength here is the wavelength inside the cavity.

**How it fits:** Use [`g_parameter`](#g_parameter) to inspect each mirror.
Follow with [`mirror_spot_radii`](#mirror_spot_radii) to check beam size on the mirrors.

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** A waist: its radius and its distance from the first mirror.

**It fails when:** an input is not valid, or the cavity is not stable and has no steady beam.

**Method:** The waist comes from the g numbers of the two mirrors.

**Sources:** How it works: docs/methods/cavity.md#cavity_waist. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### mirror_spot_radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**More detail:** The [resonator mode](https://en.wikipedia.org/wiki/Optical_cavity) must have wavefront curvature that matches each mirror.
The two g parameters determine how its radius differs between the mirrors.
The code uses the same strict stability range and symmetric confocal limit as the waist calculation.
In that limit both radii equal the square root of wavelength times length divided by pi.

**How it fits:** Use [`cavity_waist`](#cavity_waist) to find the narrowest part of the same mode.
Use [`beam_radius`](#beam_radius) to find radii at intermediate planes.

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** Two radii: on the first mirror and on the second mirror.

**It fails when:** an input is not valid, or the cavity is not stable.

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

**Sources:** How it works: docs/methods/cavity.md#mirror_spot_radii. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### gouy_phase_one_pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**More detail:** The [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) for one pass comes from the signed square root of g1 g2.
The sign follows g1, which selects the appropriate <abbr title="One of the possible values of an inverse or multivalued mathematical relation.">[phase branch](https://en.wikipedia.org/wiki/Branch_(mathematics))</abbr>.
The implementation uses atan2 and a separately evaluated 1 minus g1 g2 to reduce cancellation.
It accepts the symmetric confocal limit, where the phase is pi/2.

**How it fits:** Use [`cavity_waist`](#cavity_waist) for the beam geometry of the same two mirrors.
Use [`round_trip_gouy`](#round_trip_gouy) for a caller-built round-trip matrix.

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite.

**Result:** The phase, in radians.

**It fails when:** an input is not valid, or the cavity is not stable.

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

**Sources:** How it works: docs/methods/cavity.md#gouy_phase_one_pass. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### round_trip_stability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**More detail:** [Resonator stability](https://en.wikipedia.org/wiki/Optical_cavity) uses half the matrix trace, which is half of A plus half of D.
The code requires its absolute value to be strictly below 1 and B to be nonzero.
It returns an error outside those conditions rather than returning an unstable value.
The matrix must describe a physical round trip with determinant 1.

**How it fits:** Construct a full trip with [`system_matrix`](#system_matrix) and check its determinant with [`determinant`](#determinant).
Then use [`round_trip_q`](#round_trip_q) to find the repeating beam.

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** A number. The cavity is stable when its size is below 1.

**It fails when:** an element of `m` is not finite, or the result is too large.

**Method:** Half of the sum of A and D of the round trip matrix.

**Sources:** How it works: docs/methods/cavity.md#round_trip_stability. Sources: none named.

### round_trip_q

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**More detail:** The [self-consistent cavity mode](https://en.wikipedia.org/wiki/Optical_cavity) solves the ABCD law with output q equal to input q.
The code selects the solution with a positive imaginary part.
It uses half-trace stability and hypot to avoid unnecessary squares in the denominator.
Stability edges and an unrepresentable positive imaginary part give an error.
The supplied matrix must have determinant 1.

**How it fits:** Call [`round_trip_stability`](#round_trip_stability) to check the same matrix.
Feed the returned q to [`transform_q`](#transform_q) to check that a full trip repeats it.

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The q parameter of the repeating beam, a complex number.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

**Method:** The q law is set equal to q, and the result is solved for q.

**Sources:** How it works: docs/methods/cavity.md#round_trip_q. Sources: Laser Beams and Resonators (not read); Lasers (not read).

### round_trip_gouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**More detail:** The [cavity phase](https://en.wikipedia.org/wiki/Optical_cavity) comes from the <abbr title="One half of the sum of the diagonal matrix entries A and D.">[half trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra))</abbr> and the sign of B.
The code computes an atan2 phase from the half trace and the square root of 1 minus its square.
Negative B selects 2 pi minus that phase.
Thus the branch lies between 0 and 2 pi, with stability edges excluded.
The round-trip matrix must have determinant 1.

**How it fits:** Use [`round_trip_stability`](#round_trip_stability) to check the mode condition.
Use [`gouy_phase_one_pass`](#gouy_phase_one_pass) for one pass in a two-mirror cavity.

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The phase, in radians.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

**Method:** The arc cosine of half of the sum of A and D.

**Sources:** How it works: docs/methods/cavity.md#round_trip_gouy. Sources: Laser Beams and Resonators (not read); Lasers (not read).

## Lenses

### thick_lens_matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**More detail:** The [thick-lens matrix](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) combines refraction at both faces with travel through the glass.
Unlike a thin lens, it can change ray height between the faces.
The code includes the thickness correction to the combined surface power.
Thickness must be at least 0.
Both surrounding spaces use the same medium index.

**How it fits:** Use [`thick_lens_focal_length`](#thick_lens_focal_length) for the effective focal length alone.
Feed this matrix to [`cardinal_points`](#cardinal_points) or [`system_image`](#system_image) for positions measured from its vertices.

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, or an element of the result is too large.

**Method:** The matrices of the first face, the glass and the second face are multiplied.

**Sources:** How it works: docs/methods/lens.md#thick_lens_matrix. Sources: Principles of Optics (not read).

### thick_lens_focal_length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**More detail:** The [lensmaker relation](https://en.wikipedia.org/wiki/Lens) combines the two surface powers and their thickness correction.
The code divides the surrounding medium index by this combined power.
Equivalently, the effective focal length is minus one divided by matrix entry C.
A zero power gives no finite focal length.
Thickness must be at least 0.

**How it fits:** Use [`thick_lens_matrix`](#thick_lens_matrix) when you also need ray transport.
Use [`cardinal_points`](#cardinal_points) to distinguish effective focal length from distances to the lens vertices.

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** The focal length, in your length unit.

**It fails when:** an input is not valid, or the lens has no power (it is <abbr title="A system with zero focusing power and no finite axial focal points.">[afocal](https://en.wikipedia.org/wiki/Afocal_system)</abbr>) so the focal length is infinite.

**Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

**Sources:** How it works: docs/methods/lens.md#thick_lens_focal_length. Sources: Principles of Optics (not read).

### thin_lens_image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**More detail:** The [thin-lens equation](https://en.wikipedia.org/wiki/Thin_lens) relates object distance, image distance and focal length.
The returned magnification gives image size and orientation.
The code chooses between two ratio forms to avoid multiplying a large object distance by focal length.
An object in the <abbr title="Plane through a focal point, perpendicular to the optical axis.">[focal plane](https://en.wikipedia.org/wiki/Focal_plane)</abbr> gives no finite image.
An object distance of 0 is accepted and gives zero image distance.

**How it fits:** Use [`thin_lens`](#thin_lens) when combining the lens with other parts.
Use [`system_image`](#system_image) for a thick lens or a complete system.

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `object_distance`: distance from the object to the lens, in the same unit. Finite.

**Result:** An image: its distance behind the lens and its magnification.

**It fails when:** an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity.

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

**Sources:** How it works: docs/methods/lens.md#thin_lens_image. Sources: Principles of Optics (not read).

### abbe_number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**More detail:** The [Abbe number](https://en.wikipedia.org/wiki/Abbe_number) compares index above 1 at the d line with the F-to-C index difference.
The <abbr title="A narrow range of wavelengths associated with an atomic transition, used here to identify reference colours.">[spectral line](https://en.wikipedia.org/wiki/Spectral_line)</abbr> letters identify the caller's reference colours.
The function uses only the three supplied indices and does not look up glass data.
Equal F and C indices make the denominator zero.

**How it fits:** Give the result to [`axial_colour`](#axial_colour) for a single-lens estimate.
Use two glass values in [`achromat_powers`](#achromat_powers).

**Inputs:** `index_d`: index at the yellow d line. Finite and above 0. `index_f`: index at the blue F line. Finite and above 0. `index_c`: index at the red C line. Finite and above 0, and not equal to `index_f`.

**Result:** The Abbe number. A high number means little colour spread.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

**Sources:** How it works: docs/methods/lens.md#abbe_number. Sources: none named.

### partial_dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**More detail:** [Relative partial dispersion](https://en.wikipedia.org/wiki/Abbe_number) compares the index change over a chosen colour pair with the F-to-C change.
The ratio has no unit because both differences are refractive indices.
The caller supplies all four indices from consistent glass data.
Equal F and C indices give an error.

**How it fits:** Combine this result with [`abbe_number`](#abbe_number) in [`secondary_spectrum`](#secondary_spectrum).
It describes which colours remain separated after an achromat corrects its reference pair.

**Inputs:** `index_short`: index at the shorter wavelength. Finite and above 0. `index_long`: index at the longer wavelength. Finite and above 0. `index_f`: index at the F line. Finite and above 0. `index_c`: index at the C line. Finite and above 0, and not equal to `index_f`.

**Result:** The partial dispersion, a number without a unit.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

**Sources:** How it works: docs/methods/lens.md#partial_dispersion. Sources: none named.

### axial_colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**More detail:** The first-order [chromatic-aberration estimate](https://en.wikipedia.org/wiki/Chromatic_aberration) divides focal length by Abbe number.
It gives a signed focus difference across the reference colours.
A glass with a larger Abbe number gives a smaller shift at the same focal length.
Both arguments must be finite and nonzero.

**How it fits:** Calculate the glass value with [`abbe_number`](#abbe_number).
Use [`achromat_powers`](#achromat_powers) to cancel the reference colour shift with two lenses.

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0.

**Result:** The focus shift, in your length unit.

**It fails when:** an input is not finite or is 0, or the result is not finite.

**Method:** The focal length divided by the Abbe number.

**Sources:** How it works: docs/methods/lens.md#axial_colour. Sources: none named.

### achromat_powers

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**More detail:** An [achromatic doublet](https://en.wikipedia.org/wiki/Achromatic_lens) uses two lens powers whose reference colour shifts cancel.
The first power is total power times the first Abbe number divided by their difference.
The second power completes the requested total power.
Equal Abbe numbers cannot provide this cancellation.
Nearly equal values can require very large opposing powers.

**How it fits:** Obtain each glass value with [`abbe_number`](#abbe_number).
Use [`secondary_spectrum`](#secondary_spectrum) to estimate the colour error that remains.

**Inputs:** `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe_1`: Abbe number of the first glass. Finite and not 0. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** Two powers: one for each lens.

**It fails when:** an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite.

**Method:** The two powers add up to the total power, and their colour effects cancel.

**Sources:** How it works: docs/methods/lens.md#achromat_powers. Sources: none named.

### secondary_spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**More detail:** The [secondary spectrum](https://en.wikipedia.org/wiki/Achromatic_lens) is the residual focus difference after an achromat joins its reference colours.
The calculation multiplies focal length by the partial-dispersion difference divided by the Abbe-number difference.
Equal partial dispersions give zero shift when the other inputs are valid.
Equal Abbe numbers make the calculation undefined.

**How it fits:** Use [`achromat_powers`](#achromat_powers) to split the lens powers first.
Supply glass values from [`partial_dispersion`](#partial_dispersion) and [`abbe_number`](#abbe_number).

**Inputs:** `focal_length`: focal length of the pair, in your length unit. Finite and not 0. `partial_1`: partial dispersion of the first glass. Finite. `abbe_1`: Abbe number of the first glass. Finite and not 0. `partial_2`: partial dispersion of the second glass. Finite. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** The focus shift that stays, in your length unit.

**It fails when:** an input is not valid, the two Abbe numbers are equal, or the result is not finite.

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

**Sources:** How it works: docs/methods/lens.md#secondary_spectrum. Sources: none named.

## Focal, principal and nodal points

### cardinal_points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**More detail:** The [cardinal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics)) summarize first-order imaging without exposing each surface.
Optical power is minus output index times matrix entry C.
Front positions are measured from the input vertex and back positions from the output vertex.
C must be nonzero because an afocal system has no finite focal points.
Equal input and output indices make the corresponding nodal and <abbr title="Axis points where the principal planes of a system meet the optical axis.">[principal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics))</abbr> coincide.

**How it fits:** Build the matrix with [`system_matrix`](#system_matrix) first.
Use [`matrix_from_cardinal`](#matrix_from_cardinal) to reconstruct it or [`system_image`](#system_image) for a particular object.

**Inputs:** `m`: the system matrix. All elements are finite. `index_in`: index in front of the system. Finite and above 0. `index_out`: index behind the system. Finite and above 0.

**Result:** The power and the places of the focal, principal and <abbr title="A ray directed toward the first leaves the second at the same angle.">[nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics))</abbr>.

**It fails when:** an input is not valid, or the system has no power (an afocal system has no finite points).

**Method:** The points are read from the elements of the matrix and the two indices.

**Sources:** How it works: docs/methods/cardinal.md#cardinal_points. Sources: Principles of Optics (not read).

### system_image

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**More detail:** [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) locates the plane where the output height is independent of the starting slope for a fixed object point.
The image distance is minus (A times object distance plus B) divided by (C times object distance plus D).
Magnification is the determinant divided by that same denominator.
A zero denominator means the image is at infinity.
The matrix describes the system between its input and output reference planes before adding the object and image distances.

**How it fits:** Build the system with [`system_matrix`](#system_matrix) or [`thick_lens_matrix`](#thick_lens_matrix).
Use [`thin_lens_image`](#thin_lens_image) for a single thin lens.

**Inputs:** `m`: the system matrix, from the object plane to the image plane. All elements are finite. `object_distance`: distance from the front of the system to the object, in your length unit. Finite.

**Result:** An image: its distance and its magnification.

**It fails when:** an input is not finite, or the image is at infinity.

**Method:** The image is where the ray height after the system is 0 for any start slope.

**Sources:** How it works: docs/methods/cardinal.md#system_image. Sources: Principles of Optics (not read).

### matrix_from_cardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**More detail:** The [cardinal-point description](https://en.wikipedia.org/wiki/Cardinal_point_(optics)) reconstructs a ray matrix from power, principal-point positions and the two end indices.
The code first sets C to minus power divided by the output index.
It then chooses the remaining entries to recover the principal points and index-ratio determinant.
Zero power does not determine a finite matrix by this parameterization.

**How it fits:** Use [`cardinal_points`](#cardinal_points) for the reverse conversion.
Then pass the reconstructed matrix to [`trace_ray`](#trace_ray) or [`system_image`](#system_image).

**Inputs:** `power`: the power of the system, in 1 per your length unit. Finite and not 0. `front_principal_point`: place of the front principal point, in your length unit. Finite. `back_principal_point`: place of the back principal point, in the same unit. Finite. `index_in`: index in front. Finite and above 0. `index_out`: index behind. Finite and above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, the power is 0, or a result is not finite.

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

**Sources:** How it works: docs/methods/cardinal.md#matrix_from_cardinal. Sources: Principles of Optics (not read).

## Seidel aberrations

### surface_seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**More detail:** The [Seidel aberration model](https://en.wikipedia.org/wiki/Optical_aberration) uses two paraxial rays to estimate third-order image errors at one spherical surface.
It returns <abbr title="Focus changes with ray height even for an on-axis object.">[spherical aberration](https://en.wikipedia.org/wiki/Spherical_aberration)</abbr>, <abbr title="Off-axis image error that gives a point a comet-like shape.">[coma](https://en.wikipedia.org/wiki/Coma_(optics))</abbr>, <abbr title="Off-axis image error with distinct tangential and sagittal foci.">[astigmatism](https://en.wikipedia.org/wiki/Astigmatism_(optical_systems))</abbr>, <abbr title="Curvature of the best-focus image surface associated with the Petzval sum.">[Petzval curvature](https://en.wikipedia.org/wiki/Petzval_field_curvature)</abbr> and <abbr title="Image-position error that changes magnification across the field.">[distortion](https://en.wikipedia.org/wiki/Distortion_(optics))</abbr> coefficients.
Both rays must be supplied before refraction.
The distortion expression avoids dividing by the marginal-ray refraction invariant, so it remains defined when that invariant is zero.
These coefficients are a small-angle expansion rather than an exact image calculation.

**How it fits:** Use [`system_seidel`](#system_seidel) to add contributions across a complete lens system.
Use [`real_refract`](#real_refract) for exact single-ray bending instead.

**Inputs:** `curvature`: curvature of the surface, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite.

**Result:** The five Seidel sums for the surface.

**It fails when:** an input is not finite, an index is not above 0, or a sum is not finite.

**Method:** The third-order formulas of Seidel for a spherical surface.

**Sources:** How it works: docs/methods/seidel.md#surface_seidel. Sources: Aberrations of Optical Systems (not read). Not complete yet: textbook relation; no source was read, locator missing.

### system_seidel

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**More detail:** The [Seidel-sum method](https://en.wikipedia.org/wiki/Optical_aberration) adds corresponding coefficients from each surface.
After each contribution, the code refracts and transfers both paraxial rays to the next surface.
For s surfaces, supply s + 1 indices and s - 1 gaps when s is positive.
An empty surface list needs one index and no gaps, and returns five zeros.

**How it fits:** Use [`surface_seidel`](#surface_seidel) to inspect a single contribution.
Use [`stop_shift_seidel`](#stop_shift_seidel) to change the chief ray after computing the sums.

**Inputs:** `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface.

**Result:** The five Seidel sums for the whole system.

**It fails when:** the lists have lengths that do not fit, an input is not valid, or a sum is not finite.

**Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

**Sources:** How it works: docs/methods/seidel.md#system_seidel. Sources: Aberrations of Optical Systems (not read). Not complete yet: no source was read and no full derivation yet.

### stop_shift_seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**More detail:** The [aperture-stop](https://en.wikipedia.org/wiki/Aperture) choice determines the chief ray used in the aberration calculation.
The shift replaces that ray with itself plus e times the marginal ray.
The resulting polynomial changes coma, astigmatism and distortion while leaving spherical and Petzval sums unchanged.
Zero shift preserves all five sums.
All input and output coefficients must be finite.

**How it fits:** Start with [`surface_seidel`](#surface_seidel) or [`system_seidel`](#system_seidel).
For a thin lens with its stop at the lens, use [`thin_lens_seidel`](#thin_lens_seidel).

**Inputs:** `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite.

**Result:** The five Seidel sums for the new stop place.

**It fails when:** an input is not finite, or a result is not finite.

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

**Sources:** How it works: docs/methods/seidel.md#stop_shift_seidel. Sources: Aberrations of Optical Systems (not read).

### thin_lens_seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**More detail:** The [thin-lens aberration model](https://en.wikipedia.org/wiki/Optical_aberration) describes a lens in air with its stop at the lens.
The <abbr title="Dimensionless ratio of the sum of the face curvatures to their difference.">[shape factor](https://en.wikipedia.org/wiki/Lens)</abbr> describes how curvature is shared between its faces, while the <abbr title="Dimensionless descriptor of object and image placement in the thin-lens aberration model.">[position factor](https://en.wikipedia.org/wiki/Optical_aberration)</abbr> describes the object and image arrangement.
The <abbr title="Index times a signed combination of the two ray heights and slopes, preserved in first-order transport.">[Lagrange invariant](https://en.wikipedia.org/wiki/Optical_invariant)</abbr> combines the two ray heights and slopes with refractive index and stays constant through ideal paraxial transport.
In this model the distortion coefficient is zero.
The glass index must exceed 1.

**How it fits:** Use [`best_form_shape`](#best_form_shape) to choose the shape with minimum spherical coefficient.
Use [`system_seidel`](#system_seidel) for separated surfaces with finite thickness.

**Inputs:** `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lens_index`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite.

**Result:** The five Seidel sums for the lens.

**It fails when:** an input is not valid, or a sum is not finite.

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

**Sources:** How it works: docs/methods/seidel.md#thin_lens_seidel. Sources: Aberrations of Optical Systems (not read). Not complete yet: textbook relation; no source was read, locator missing.

### best_form_shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**More detail:** The [spherical-aberration](https://en.wikipedia.org/wiki/Spherical_aberration) coefficient of a thin lens is <abbr title="Dependence containing terms up to the second power of a variable.">[quadratic](https://en.wikipedia.org/wiki/Quadratic_function)</abbr> in its shape factor.
Setting its <abbr title="Rate at which a function changes with its argument.">[derivative](https://en.wikipedia.org/wiki/Derivative)</abbr> to zero gives the returned shape for a fixed index and object-position factor.
This optimizes the spherical term alone.
The model assumes a thin lens in air with its stop at the lens and an index above 1.

**How it fits:** Pass the returned shape to [`thin_lens_seidel`](#thin_lens_seidel).
Compare all five coefficients there before choosing a lens shape.

**Inputs:** `lens_index`: index of the glass. Finite and above 1. `position`: the object position factor. Finite.

**Result:** The shape factor of the best lens.

**It fails when:** an input is not finite, `lens_index` is not above 1, or the result is not finite.

**Method:** The shape that sets the spherical sum to its smallest value.

**Sources:** How it works: docs/methods/seidel.md#best_form_shape. Sources: Aberrations of Optical Systems (not read). Not complete yet: textbook relation; no source was read, locator missing.

## rayleigh_range_batch
**In plain words:** Find the Rayleigh range for each beam in a list.

**More detail:** The [Gaussian-beam relation](https://en.wikipedia.org/wiki/Gaussian_beam) is applied independently at each slice position.
Each lane, meaning one position in the input and output lists, produces the scalar result bits or scalar error.
All slices must have the same length, and empty slices succeed.
A length mismatch leaves every output entry unchanged.

**How it fits:** Use [`rayleigh_range`](#rayleigh_range) for one beam.
Inspect [`batch_kernel`](#batch_kernel) to identify the active batch method.

**Availability:** Rust only. Equal-length slices return scalar values or errors; a length error leaves output unchanged.

**Inputs:** Equal-length slices of `waist_radius`, vacuum `wavelength` and `index`, plus a mutable `output` slice. Scalar input units and domain rules apply to each position.

**Result:** One scalar Rayleigh range or error per output position.

**It fails when:** slice lengths differ; invalid beam inputs become errors at their own output positions.

**Method:** Apply the scalar Rayleigh-range formula independently to each position.

## divergence_half_angle_batch
**In plain words:** Find the far-field half-angle for each beam in a list.

**More detail:** The [Gaussian-beam divergence relation](https://en.wikipedia.org/wiki/Gaussian_beam) is applied independently to each set of waist radius, wavelength and index.
Each output position receives the corresponding scalar value or error.
Equal-length empty slices succeed.
A length mismatch returns a batch error before writing output.

**How it fits:** Use [`divergence_half_angle`](#divergence_half_angle) for one beam.
Pair this call with [`rayleigh_range_batch`](#rayleigh_range_batch) to describe many beam waists.

**Availability:** Rust only. Equal-length slices return scalar values or errors; a length error leaves output unchanged.

**Inputs:** Equal-length slices of `waist_radius`, vacuum `wavelength` and `index`, plus a mutable `output` slice. Scalar input units and domain rules apply to each position.

**Result:** One scalar far-field half-angle in radians or error per output position.

**It fails when:** slice lengths differ; invalid beam inputs become errors at their own output positions.

**Method:** Apply the scalar divergence formula independently to each position.

## batch_kernel
**In plain words:** Get the name of the method that runs the batch functions.

**More detail:** The <abbr title="Single instruction, multiple data: one processor instruction operates on several values.">[SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data)</abbr> feature can select a method that processes several values in one machine instruction.
This call reports `scalar`, `avx2` or `neon` according to the compiled feature and available processor support.
The scalar method processes values individually.
The name reports the active choice rather than changing it.

**How it fits:** Use this to describe the method used by [`rayleigh_range_batch`](#rayleigh_range_batch) and [`divergence_half_angle_batch`](#divergence_half_angle_batch).
Their per-value results follow the scalar functions.

**Availability:** Rust only. The current method is `scalar`.

**Inputs:** None.

**Result:** The static method name `scalar`, `avx2` or `neon`.

**It fails when:** Never.

**Method:** Report the compiled and available batch implementation.

## Number types

Each function `name` takes `f64`; `name_f32` takes `f32` and rounds the result once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact when its rational value fits in the shared `Fraction` type; otherwise the call returns an error. An integer that `f64` cannot hold exactly is also an error, not a rounded input.

For example, `propagation(0.5_f64)` returns a matrix with `b = 0.5`; `propagation_f32(0.5_f32)` returns `b = 0.5_f32`; `thin_lens_u(Measured::new(0.5, 0.01)?)` returns a matrix entry `c = -2 ± 0.04`; and `g_parameter_ratio(3, (1, 6))` returns the exact fraction `1/2`.

The full list of forms is in `docs/number-forms.tsv`.

## Numbers with an uncertainty

Use these calls when each input is a measured number with a standard deviation. The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side. The plain calls above do not change. Each `_u` call takes one `Measured` (value, standard deviation) for each real input, in the order of the plain call, and gives the same value as the plain call with its standard deviation. A result near the limit of an input (within 2 standard deviations) carries a `near_limit` warning that names the input. Each `_propagate` call takes arrays of values and standard deviations and an optional correlation matrix, and also gives the full gradient. The gaussian functions have no jump and no corner; an input at or below 0 is an error, as in the plain call.

In Java, each function in this section is a method with the same name as the plain method, and it takes one `Measured` for each real input, in the order of the plain method. It gives a `Propagated`. Each `_propagate` call is the method `<name>Propagate` of `ParaxialUncertain`, for example `thinLensImagePropagate` for `thin_lens_image_propagate`. See the section "Numbers with an uncertainty" in [the Java page](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md). Plain Java calls do not change.

In Fortran, each function in this section has a second form under the plain name. It takes one `measured` for each real input, in the order of the plain procedure, and gives a `measured_result` (an array of them for a record result). Use the modules `ricemath_paraxial_uncertain` and `ricemath_paraxial_uncertain_forms`. Fortran has no single-precision form with an uncertainty. See the section "More functions with an uncertainty" in [the Fortran page](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md).

### rayleigh_range_u

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above 0 gives the `near_limit` warning.

**How it fits:** Use [`rayleigh_range`](#rayleigh_range) when you have plain numbers.

**Inputs:** `waist_radius, wavelength, index`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `rayleigh_range`.

### rayleigh_range_propagate

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above 0 gives the `near_limit` warning.

**How it fits:** Use [`rayleigh_range`](#rayleigh_range) when you have plain numbers.

**Inputs:** `waist_radius, wavelength, index`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `rayleigh_range`.

### beam_radius_u

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above 0 gives the `near_limit` warning.

**How it fits:** Use [`beam_radius`](#beam_radius) when you have plain numbers.

**Inputs:** `waist_radius, rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `beam_radius`.

### beam_radius_propagate

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above 0 gives the `near_limit` warning.

**How it fits:** Use [`beam_radius`](#beam_radius) when you have plain numbers.

**Inputs:** `waist_radius, rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `beam_radius`.

### wavefront_curvature_u

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above 0 gives the `near_limit` warning.

**How it fits:** Use [`wavefront_curvature`](#wavefront_curvature) when you have plain numbers.

**Inputs:** `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `wavefront_curvature`.

### wavefront_curvature_propagate

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above 0 gives the `near_limit` warning.

**How it fits:** Use [`wavefront_curvature`](#wavefront_curvature) when you have plain numbers.

**Inputs:** `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `wavefront_curvature`.

### gouy_phase_u

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above 0 gives the `near_limit` warning.

**How it fits:** Use [`gouy_phase`](#gouy_phase) when you have plain numbers.

**Inputs:** `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `gouy_phase`.

### gouy_phase_propagate

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above 0 gives the `near_limit` warning.

**How it fits:** Use [`gouy_phase`](#gouy_phase) when you have plain numbers.

**Inputs:** `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `gouy_phase`.

### waist_after_system_u

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`waist_after_system`](#waist_after_system) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `waist_after_system`.

### waist_after_system_propagate

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`waist_after_system`](#waist_after_system) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `waist_after_system`.

### mode_matching_distances_u

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`mode_matching_distances`](#mode_matching_distances) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `mode_matching_distances`.

### mode_matching_distances_propagate

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`mode_matching_distances`](#mode_matching_distances) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `mode_matching_distances`.

### system_image_u

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`system_image`](#system_image) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `system_image`.

### system_image_propagate

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`system_image`](#system_image) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `system_image`.

### cardinal_points_u

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`cardinal_points`](#cardinal_points) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `cardinal_points`.

### cardinal_points_propagate

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`cardinal_points`](#cardinal_points) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `cardinal_points`.

### matrix_from_cardinal_u

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`matrix_from_cardinal`](#matrix_from_cardinal) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `matrix_from_cardinal`.

### matrix_from_cardinal_propagate

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`matrix_from_cardinal`](#matrix_from_cardinal) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `matrix_from_cardinal`.

### g_parameter_u

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`g_parameter`](#g_parameter) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `g_parameter`.

### g_parameter_propagate

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`g_parameter`](#g_parameter) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `g_parameter`.

### gouy_phase_one_pass_u

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`gouy_phase_one_pass`](#gouy_phase_one_pass) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `gouy_phase_one_pass`.

### gouy_phase_one_pass_propagate

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`gouy_phase_one_pass`](#gouy_phase_one_pass) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `gouy_phase_one_pass`.

### cavity_waist_u

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`cavity_waist`](#cavity_waist) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `cavity_waist`.

### cavity_waist_propagate

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`cavity_waist`](#cavity_waist) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `cavity_waist`.

### mirror_spot_radii_u

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`mirror_spot_radii`](#mirror_spot_radii) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `mirror_spot_radii`.

### mirror_spot_radii_propagate

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. An input less than 2 standard deviations from the edge of its range gives the `near_limit` warning. An output with no single finite slope is unavailable, with a reason.

**How it fits:** Use [`mirror_spot_radii`](#mirror_spot_radii) when you have plain numbers.

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `mirror_spot_radii`.

## Words to know

Many terms link to the English Wikipedia article for further reading. The links are reading aids only. They are not sources of the facts in this guide.

- **[Paraxial](https://en.wikipedia.org/wiki/Paraxial_approximation):** describes light rays that stay close to the main line of the system and make only small angles with it.
- **[Optical axis](https://en.wikipedia.org/wiki/Optical_axis):** the straight line through the centre of the lenses and mirrors.
- **[Ray](https://en.wikipedia.org/wiki/Ray_(optics)):** one line of light. Here it has a height above the axis and a slope.
- **[Slope](https://en.wikipedia.org/wiki/Slope):** the direction coordinate of a ray relative to the axis. For paraxial rays it is the small angle in radians; for exact rays it is the tangent of the angle, nearly equal to that angle when small.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** a unit of angle. A half turn is about 3.14159 radians.
- **[Ray matrix (ABCD matrix)](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis):** a table of four numbers that tells how an optical part changes the height and slope of a ray.
- **[Focal length](https://en.wikipedia.org/wiki/Focal_length):** the distance from a lens to the point where parallel light meets.
- **[Curvature](https://en.wikipedia.org/wiki/Curvature):** one divided by the radius of a curved surface. A flat surface has curvature 0.
- **[Refractive index](https://en.wikipedia.org/wiki/Refractive_index):** a number that tells how much a material slows light. Vacuum has index 1.
- **[Wavelength](https://en.wikipedia.org/wiki/Wavelength):** the distance between two crests of a light wave. This library uses the wavelength in vacuum.
- **[Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam):** a laser beam whose brightness is highest in the middle and falls off smoothly to the sides.
- **[Waist](https://en.wikipedia.org/wiki/Gaussian_beam):** the narrowest place of a beam.
- **[Beam radius](https://en.wikipedia.org/wiki/Gaussian_beam):** the distance from the beam centre to where the brightness falls to 1/e^2 (about 13.5 percent) of its centre value.
- **[Rayleigh range](https://en.wikipedia.org/wiki/Rayleigh_length):** the distance from the waist over which the beam area doubles.
- **[Divergence](https://en.wikipedia.org/wiki/Beam_divergence):** the angle at which a beam spreads out far from its waist.
- **[Wavefront curvature](https://en.wikipedia.org/wiki/Wavefront):** how much the surface of equal phase of the beam bends at one place.
- **[Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase):** an extra phase shift that a beam gets when it passes through its waist.
- **[q parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter):** one complex number that holds both the position and the size of a beam.
- **[M squared (M2)](https://en.wikipedia.org/wiki/M_squared):** a number, 1 or more, that tells how far a real beam is from an ideal Gaussian beam.
- **[Cavity](https://en.wikipedia.org/wiki/Optical_cavity):** a space between two mirrors that traps light.
- **[Stable cavity](https://en.wikipedia.org/wiki/Optical_cavity):** a cavity that holds a steady beam. The g parameters tell if it is stable.
- **[Principal points and nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics)):** special places on the axis that let you treat a thick system as a thin lens.
- **[Abbe number](https://en.wikipedia.org/wiki/Abbe_number):** a number that tells how much the index of a glass changes with colour.
- **[Seidel sums](https://en.wikipedia.org/wiki/Optical_aberration):** five numbers that tell how large the main image errors (aberrations) of an optical surface are.
- **[Aberration](https://en.wikipedia.org/wiki/Optical_aberration):** an error that makes an image blurred or bent.
- **[Thin lens](https://en.wikipedia.org/wiki/Thin_lens):** a lens whose thickness is so small that it does not matter.
- **[Magnification](https://en.wikipedia.org/wiki/Magnification):** the image size divided by the object size. A negative value means the image is upside down.
- **[identity matrix](https://en.wikipedia.org/wiki/Identity_matrix):** Matrix that leaves every input vector unchanged.
- **[optical power](https://en.wikipedia.org/wiki/Optical_power):** Focusing strength; in this matrix convention it is minus output index times C.
- **[finite number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** A representable number that is neither infinity nor NaN.
- **[NaN](https://en.wikipedia.org/wiki/NaN):** Not a number: a floating-point marker for an undefined numerical value.
- **[Overflow](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** A numerical result exceeds the largest magnitude the number type can represent.
- **[complex number](https://en.wikipedia.org/wiki/Complex_number):** A number with a real component and an imaginary component multiplying the square root of minus one.
- **[real and imaginary parts](https://en.wikipedia.org/wiki/Complex_number):** The two real-valued coordinates of a complex number.
- **[aperture stop](https://en.wikipedia.org/wiki/Aperture):** Opening that limits the cone of rays accepted from an object point.
- **[marginal ray](https://en.wikipedia.org/wiki/Ray_(optics)):** Ray from an axial object point through the edge of the aperture stop.
- **[chief ray](https://en.wikipedia.org/wiki/Ray_(optics)):** Ray from an object point through the centre of the aperture stop.
- **[doublet](https://en.wikipedia.org/wiki/Doublet_(lens)):** Two lenses used as one optical group.
- **[hypot](https://en.wikipedia.org/wiki/Hypot):** A scaled calculation of the square root of a sum of two squares.
- **[atan2](https://en.wikipedia.org/wiki/Atan2):** Two-argument arctangent that preserves quadrant information without first dividing the arguments.
- **[Smith's complex division](https://en.wikipedia.org/wiki/Complex_number):** Complex division that branches on the larger denominator component to avoid unnecessary squared terms.
- **[confocal](https://en.wikipedia.org/wiki/Optical_cavity):** Two-mirror geometry in which both mirror radii equal their separation.
- **[determinant](https://en.wikipedia.org/wiki/Determinant):** For a two by two matrix, A times D minus B times C.
- **[afocal](https://en.wikipedia.org/wiki/Afocal_system):** A system with zero focusing power and no finite axial focal points.
- **[Lagrange invariant](https://en.wikipedia.org/wiki/Optical_invariant):** Index times a signed combination of the two ray heights and slopes, preserved in first-order transport.
- **[Petzval curvature](https://en.wikipedia.org/wiki/Petzval_field_curvature):** Curvature of the best-focus image surface associated with the Petzval sum.
- **[coma](https://en.wikipedia.org/wiki/Coma_(optics)):** Off-axis image error that gives a point a comet-like shape.
- **[astigmatism](https://en.wikipedia.org/wiki/Astigmatism_(optical_systems)):** Off-axis image error with distinct tangential and sagittal foci.
- **[distortion](https://en.wikipedia.org/wiki/Distortion_(optics)):** Image-position error that changes magnification across the field.
- **[spherical aberration](https://en.wikipedia.org/wiki/Spherical_aberration):** Focus changes with ray height even for an on-axis object.
- **[shape factor](https://en.wikipedia.org/wiki/Lens):** Dimensionless ratio of the sum of the face curvatures to their difference.
- **[position factor](https://en.wikipedia.org/wiki/Optical_aberration):** Dimensionless descriptor of object and image placement in the thin-lens aberration model.
- **[derivative](https://en.wikipedia.org/wiki/Derivative):** Rate at which a function changes with its argument.
- **[quadratic](https://en.wikipedia.org/wiki/Quadratic_function):** Dependence containing terms up to the second power of a variable.
- **[half trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra)):** One half of the sum of the diagonal matrix entries A and D.
- **[total internal reflection](https://en.wikipedia.org/wiki/Total_internal_reflection):** No propagating transmitted ray exists because the incidence angle exceeds the critical angle.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### divergence_half_angle_u

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`divergence_half_angle`](#divergence_half_angle) when you have plain numbers.

**Inputs:** `waist_radius, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `divergence_half_angle`.

### divergence_half_angle_propagate

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`divergence_half_angle`](#divergence_half_angle) when you have plain numbers.

**Inputs:** `waist_radius, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `divergence_half_angle`.

### waist_from_beam_u

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`waist_from_beam`](#waist_from_beam) when you have plain numbers.

**Inputs:** `beam_radius, curvature, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `waist_from_beam`.

### waist_from_beam_propagate

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`waist_from_beam`](#waist_from_beam) when you have plain numbers.

**Inputs:** `beam_radius, curvature, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `waist_from_beam`.

### rayleigh_range_m2_u

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`rayleigh_range_m2`](#rayleigh_range_m2) when you have plain numbers.

**Inputs:** `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `rayleigh_range_m2`.

### rayleigh_range_m2_propagate

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`rayleigh_range_m2`](#rayleigh_range_m2) when you have plain numbers.

**Inputs:** `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `rayleigh_range_m2`.

### divergence_half_angle_m2_u

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`divergence_half_angle_m2`](#divergence_half_angle_m2) when you have plain numbers.

**Inputs:** `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `divergence_half_angle_m2`.

### divergence_half_angle_m2_propagate

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`divergence_half_angle_m2`](#divergence_half_angle_m2) when you have plain numbers.

**Inputs:** `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `divergence_half_angle_m2`.

### gouy_phase_hermite_gauss_u

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) when you have plain numbers.

**Inputs:** `rayleigh_range, z (m and n stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `gouy_phase_hermite_gauss`.

### gouy_phase_hermite_gauss_propagate

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) when you have plain numbers.

**Inputs:** `rayleigh_range, z (m and n stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `gouy_phase_hermite_gauss`.

### gouy_phase_laguerre_gauss_u

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) when you have plain numbers.

**Inputs:** `rayleigh_range, z (p and l stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `gouy_phase_laguerre_gauss`.

### gouy_phase_laguerre_gauss_propagate

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) when you have plain numbers.

**Inputs:** `rayleigh_range, z (p and l stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `gouy_phase_laguerre_gauss`.

### thick_lens_matrix_u

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`thick_lens_matrix`](#thick_lens_matrix) when you have plain numbers.

**Inputs:** `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thick_lens_matrix`.

### thick_lens_matrix_propagate

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`thick_lens_matrix`](#thick_lens_matrix) when you have plain numbers.

**Inputs:** `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thick_lens_matrix`.

### thick_lens_focal_length_u

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when the lens power is within 2 standard deviations of 0.

**How it fits:** Use [`thick_lens_focal_length`](#thick_lens_focal_length) when you have plain numbers.

**Inputs:** `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thick_lens_focal_length`.

### thick_lens_focal_length_propagate

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when the lens power is within 2 standard deviations of 0.

**How it fits:** Use [`thick_lens_focal_length`](#thick_lens_focal_length) when you have plain numbers.

**Inputs:** `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thick_lens_focal_length`.

### thin_lens_image_u

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Both outputs are unavailable when the object is within 2 standard deviations of the focal point.

**How it fits:** Use [`thin_lens_image`](#thin_lens_image) when you have plain numbers.

**Inputs:** `focal_length, object_distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thin_lens_image`.

### thin_lens_image_propagate

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Both outputs are unavailable when the object is within 2 standard deviations of the focal point.

**How it fits:** Use [`thin_lens_image`](#thin_lens_image) when you have plain numbers.

**Inputs:** `focal_length, object_distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thin_lens_image`.

### abbe_number_u

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when `index_f - index_c` is within 2 standard deviations of 0.

**How it fits:** Use [`abbe_number`](#abbe_number) when you have plain numbers.

**Inputs:** `index_d, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `abbe_number`.

### abbe_number_propagate

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when `index_f - index_c` is within 2 standard deviations of 0.

**How it fits:** Use [`abbe_number`](#abbe_number) when you have plain numbers.

**Inputs:** `index_d, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `abbe_number`.

### partial_dispersion_u

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when `index_f - index_c` is within 2 standard deviations of 0.

**How it fits:** Use [`partial_dispersion`](#partial_dispersion) when you have plain numbers.

**Inputs:** `index_short, index_long, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `partial_dispersion`.

### partial_dispersion_propagate

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when `index_f - index_c` is within 2 standard deviations of 0.

**How it fits:** Use [`partial_dispersion`](#partial_dispersion) when you have plain numbers.

**Inputs:** `index_short, index_long, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `partial_dispersion`.

### axial_colour_u

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when `abbe` is within 2 standard deviations of 0.

**How it fits:** Use [`axial_colour`](#axial_colour) when you have plain numbers.

**Inputs:** `focal_length, abbe`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `axial_colour`.

### axial_colour_propagate

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when `abbe` is within 2 standard deviations of 0.

**How it fits:** Use [`axial_colour`](#axial_colour) when you have plain numbers.

**Inputs:** `focal_length, abbe`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `axial_colour`.

### achromat_powers_u

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Both outputs are unavailable when `abbe_1 - abbe_2` is within 2 standard deviations of 0.

**How it fits:** Use [`achromat_powers`](#achromat_powers) when you have plain numbers.

**Inputs:** `power, abbe_1, abbe_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `achromat_powers`.

### achromat_powers_propagate

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Both outputs are unavailable when `abbe_1 - abbe_2` is within 2 standard deviations of 0.

**How it fits:** Use [`achromat_powers`](#achromat_powers) when you have plain numbers.

**Inputs:** `power, abbe_1, abbe_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `achromat_powers`.

### secondary_spectrum_u

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when the two Abbe numbers are within 2 standard deviations of each other.

**How it fits:** Use [`secondary_spectrum`](#secondary_spectrum) when you have plain numbers.

**Inputs:** `focal_length, abbe_1, abbe_2, partial_1, partial_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `secondary_spectrum`.

### secondary_spectrum_propagate

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when the two Abbe numbers are within 2 standard deviations of each other.

**How it fits:** Use [`secondary_spectrum`](#secondary_spectrum) when you have plain numbers.

**Inputs:** `focal_length, abbe_1, abbe_2, partial_1, partial_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `secondary_spectrum`.

### propagation_u

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`propagation`](#propagation) when you have plain numbers.

**Inputs:** `distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `propagation`.

### propagation_propagate

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`propagation`](#propagation) when you have plain numbers.

**Inputs:** `distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `propagation`.

### thin_lens_u

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`thin_lens`](#thin_lens) when you have plain numbers.

**Inputs:** `focal_length`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thin_lens`.

### thin_lens_propagate

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`thin_lens`](#thin_lens) when you have plain numbers.

**Inputs:** `focal_length`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thin_lens`.

### curved_mirror_u

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_mirror`](#curved_mirror) when you have plain numbers.

**Inputs:** `curvature`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `curved_mirror`.

### curved_mirror_propagate

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_mirror`](#curved_mirror) when you have plain numbers.

**Inputs:** `curvature`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `curved_mirror`.

### curved_interface_u

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_interface`](#curved_interface) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `curved_interface`.

### curved_interface_propagate

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_interface`](#curved_interface) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `curved_interface`.

### grin_medium_u

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. A gradient near 0 gives a corner with the `near_limit` warning.

**How it fits:** Use [`grin_medium`](#grin_medium) when you have plain numbers.

**Inputs:** `length, gradient`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `grin_medium`.

### grin_medium_propagate

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. A gradient near 0 gives a corner with the `near_limit` warning.

**How it fits:** Use [`grin_medium`](#grin_medium) when you have plain numbers.

**Inputs:** `length, gradient`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `grin_medium`.

### real_refract_u

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Near grazing incidence or total internal reflection an output is unavailable or carries a corner warning.

**How it fits:** Use [`real_refract`](#real_refract) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `real_refract`.

### real_refract_propagate

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Near grazing incidence or total internal reflection an output is unavailable or carries a corner warning.

**How it fits:** Use [`real_refract`](#real_refract) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `real_refract`.

### real_transfer_u

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`real_transfer`](#real_transfer) when you have plain numbers.

**Inputs:** `distance, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `real_transfer`.

### real_transfer_propagate

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`real_transfer`](#real_transfer) when you have plain numbers.

**Inputs:** `distance, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `real_transfer`.

### surface_seidel_u

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`surface_seidel`](#surface_seidel) when you have plain numbers.

**Inputs:** `curvature, indices, marginal and chief rays`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `surface_seidel`. Not complete yet: same as surface_seidel, which is in this list.

### surface_seidel_propagate

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`surface_seidel`](#surface_seidel) when you have plain numbers.

**Inputs:** `curvature, indices, marginal and chief rays`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `surface_seidel`. Not complete yet: same as surface_seidel, which is in this list.

### stop_shift_seidel_u

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`stop_shift_seidel`](#stop_shift_seidel) when you have plain numbers.

**Inputs:** `the five sums and the shift`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `stop_shift_seidel`.

### stop_shift_seidel_propagate

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`stop_shift_seidel`](#stop_shift_seidel) when you have plain numbers.

**Inputs:** `the five sums and the shift`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `stop_shift_seidel`.

### thin_lens_seidel_u

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no interior seam; a lens index within 2 standard deviations of 1 gives an unavailable output.

**How it fits:** Use [`thin_lens_seidel`](#thin_lens_seidel) when you have plain numbers.

**Inputs:** `power, lens_index, shape, position, height, lagrange`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thin_lens_seidel`. Not complete yet: same as thin_lens_seidel, which is in this list.

### thin_lens_seidel_propagate

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no interior seam; a lens index within 2 standard deviations of 1 gives an unavailable output.

**How it fits:** Use [`thin_lens_seidel`](#thin_lens_seidel) when you have plain numbers.

**Inputs:** `power, lens_index, shape, position, height, lagrange`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `thin_lens_seidel`. Not complete yet: same as thin_lens_seidel, which is in this list.

### best_form_shape_u

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`best_form_shape`](#best_form_shape) when you have plain numbers.

**Inputs:** `lens_index, position`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `best_form_shape`. Not complete yet: same as best_form_shape, which is in this list.

### best_form_shape_propagate

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`best_form_shape`](#best_form_shape) when you have plain numbers.

**Inputs:** `lens_index, position`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `best_form_shape`. Not complete yet: same as best_form_shape, which is in this list.

### compose_u

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. There is no jump, no corner and no range edge.

**How it fits:** Use [`compose`](#compose) when you have plain numbers.

**Inputs:** `second, first: each of the 4 elements of both matrices`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `compose`.

### compose_propagate

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. There is no jump, no corner and no range edge.

**How it fits:** Use [`compose`](#compose) when you have plain numbers.

**Inputs:** `second, first: each of the 4 elements of both matrices`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `compose`.

### determinant_u

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. There is no jump, no corner and no range edge.

**How it fits:** Use [`determinant`](#determinant) when you have plain numbers.

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `determinant`.

### determinant_propagate

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. There is no jump, no corner and no range edge.

**How it fits:** Use [`determinant`](#determinant) when you have plain numbers.

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `determinant`.

### matrix_power_u

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. The polynomial of each n has no seam.

**How it fits:** Use [`matrix_power`](#matrix_power) when you have plain numbers.

**Inputs:** `m: each of the 4 elements; n stays an exact integer`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `matrix_power`.

### matrix_power_propagate

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. The polynomial of each n has no seam.

**How it fits:** Use [`matrix_power`](#matrix_power) when you have plain numbers.

**Inputs:** `m: each of the 4 elements; n stays an exact integer`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `matrix_power`.

### trace_ray_u

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. There is no jump, no corner and no range edge.

**How it fits:** Use [`trace_ray`](#trace_ray) when you have plain numbers.

**Inputs:** `m, ray: each of the 4 elements and the height and the slope`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `trace_ray`.

### trace_ray_propagate

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. There is no jump, no corner and no range edge.

**How it fits:** Use [`trace_ray`](#trace_ray) when you have plain numbers.

**Inputs:** `m, ray: each of the 4 elements and the height and the slope`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `trace_ray`.

### transform_q_u

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. An imaginary part less than 2 standard deviations above 0 gives the `near_limit` warning. Within 2 standard deviations of the pole C q + D = 0 an output is unavailable. The switch of the division at abs(dr) = abs(di) changes no slope.

**How it fits:** Use [`transform_q`](#transform_q) when you have plain numbers.

**Inputs:** `m, q: each of the 4 elements and the real and imaginary part of q`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `transform_q`.

### transform_q_propagate

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. An imaginary part less than 2 standard deviations above 0 gives the `near_limit` warning. Within 2 standard deviations of the pole C q + D = 0 an output is unavailable. The switch of the division at abs(dr) = abs(di) changes no slope.

**How it fits:** Use [`transform_q`](#transform_q) when you have plain numbers.

**Inputs:** `m, q: each of the 4 elements and the real and imaginary part of q`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `transform_q`.

### mode_overlap_u

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. An imaginary part less than 2 standard deviations above 0 gives the `near_limit` warning. The clamp at 1 changes no slope.

**How it fits:** Use [`mode_overlap`](#mode_overlap) when you have plain numbers.

**Inputs:** `q1, q2: the real and imaginary part of each`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `mode_overlap`.

### mode_overlap_propagate

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. An imaginary part less than 2 standard deviations above 0 gives the `near_limit` warning. The clamp at 1 changes no slope.

**How it fits:** Use [`mode_overlap`](#mode_overlap) when you have plain numbers.

**Inputs:** `q1, q2: the real and imaginary part of each`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `mode_overlap`.

### round_trip_q_u

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. Within 2 standard deviations of b = 0 an output is unavailable (abs(b) has a corner). The `near_limit` warning shows when abs(t) is within 2 standard deviations of 1.

**How it fits:** Use [`round_trip_q`](#round_trip_q) when you have plain numbers.

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `round_trip_q`.

### round_trip_q_propagate

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. Within 2 standard deviations of b = 0 an output is unavailable (abs(b) has a corner). The `near_limit` warning shows when abs(t) is within 2 standard deviations of 1.

**How it fits:** Use [`round_trip_q`](#round_trip_q) when you have plain numbers.

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `round_trip_q`.

### round_trip_gouy_u

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. Within 2 standard deviations of b = 0 the output is unavailable (the phase jumps). The `near_limit` warning shows when abs(t) is within 2 standard deviations of 1.

**How it fits:** Use [`round_trip_gouy`](#round_trip_gouy) when you have plain numbers.

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `round_trip_gouy`.

### round_trip_gouy_propagate

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. Within 2 standard deviations of b = 0 the output is unavailable (the phase jumps). The `near_limit` warning shows when abs(t) is within 2 standard deviations of 1.

**How it fits:** Use [`round_trip_gouy`](#round_trip_gouy) when you have plain numbers.

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `round_trip_gouy`.

### round_trip_stability_u

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. Within 2 standard deviations of b = 0 the output is unavailable (an excluded edge). The `near_limit` warning shows when abs(t) is within 2 standard deviations of 1.

**How it fits:** Use [`round_trip_stability`](#round_trip_stability) when you have plain numbers.

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `round_trip_stability`.

### round_trip_stability_propagate

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. Each real number in a grouped input is one measured input, in the order of its fields. Within 2 standard deviations of b = 0 the output is unavailable (an excluded edge). The `near_limit` warning shows when abs(t) is within 2 standard deviations of 1.

**How it fits:** Use [`round_trip_stability`](#round_trip_stability) when you have plain numbers.

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

**Sources:** Same method and sources as `round_trip_stability`.

### hermite_gauss_amplitude_u

**In plain words:** Gives the Hermite-Gauss field and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** `l`, `m` as plain orders; measured `x`, `y`, `z`, `waist_radius`, `wavelength`, `index`.

**Result:** Two uncertain values `[re, im]`.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `hermite_gauss_amplitude`; first-order propagation with checked numerical slopes.

### hermite_gauss_intensity_u

**In plain words:** Gives the Hermite-Gauss intensity and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`hermite_gauss_intensity`](#hermite_gauss_intensity) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** `l`, `m` as plain orders; measured `x`, `y`, `z`, `waist_radius`, `wavelength`, `index`.

**Result:** One uncertain intensity.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `hermite_gauss_intensity`; first-order propagation with checked numerical slopes.

### laguerre_gauss_amplitude_u

**In plain words:** Gives the Laguerre-Gauss field and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** `p`, `l` as plain orders; measured `r`, `phi`, `z`, `waist_radius`, `wavelength`, `index`.

**Result:** Two uncertain values `[re, im]`.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `laguerre_gauss_amplitude`; first-order propagation with checked numerical slopes.

### laguerre_gauss_intensity_u

**In plain words:** Gives the Laguerre-Gauss intensity and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`laguerre_gauss_intensity`](#laguerre_gauss_intensity) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** `p`, `l` as plain orders; measured `r`, `phi`, `z`, `waist_radius`, `wavelength`, `index`.

**Result:** One uncertain intensity.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `laguerre_gauss_intensity`; first-order propagation with checked numerical slopes.

### elliptical_gauss_amplitude_u

**In plain words:** Gives the elliptical Gaussian field and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`elliptical_gauss_amplitude`](#elliptical_gauss_amplitude) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** Measured arrays `position = [x, y, z]`, `waists = [waist_x, waist_y]`, `waist_places = [z0_x, z0_y]`, then measured `wavelength` and `index`.

**Result:** Two uncertain values `[re, im]`.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `elliptical_gauss_amplitude`; first-order propagation with checked numerical slopes.
