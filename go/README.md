# paraxial

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

`paraxial` is the Go package of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `ThinLensImage` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a result and an error value.

The package covers ray transfer matrices, Gaussian beams, laser cavities, lenses, cardinal points, chromatic quantities and Seidel sums.
It is a port of the Rust crate `ricemath-paraxial` of the same repository.
It is pure Go. It uses the standard library only. It needs no cgo and no other module.

The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

## Install

Install the module in your Go application:

```sh
go get ricemath.com/paraxial@latest
```

For direct access to the repository (`GOPROXY=direct`), use Go 1.25 or later.
You can also build from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-paraxial.git
cd ricemath-paraxial/go
go build ./...
go test ./...
```

To use the package in your own program, put your program next to the checkout and join both with a Go workspace:

```sh
mkdir myapp
cd myapp
go mod init example.com/myapp
go work init . ../ricemath-paraxial/go
```

- **Go version:** Go 1.24 or later (the `go` line of `go.mod`).
- **Platforms:** the package builds and vets for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x. It needs no C compiler.
- **Import line:**

```go
import paraxial "ricemath.com/paraxial"
```

## Quick start

This program sends a beam with q parameter `i` metres through a lens with focal length 0.1 metres.
At the input plane, the beam is at its waist and its Rayleigh range is 1 metre.
The program prints the new q parameter in metres.

```go
package main

import (
	"fmt"

	paraxial "ricemath.com/paraxial"
)

func main() {
	m := paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0)
	q, err := paraxial.TransformQ(m, paraxial.NewComplex(0.0, 1.0))
	if err != nil {
		panic(err)
	}
	fmt.Printf("transform_q: %.10g %.10g\n", q.Re, q.Im)
}
```

```text
transform_q: -0.09900990099 0.009900990099
```

This program shows an error. A gap of NaN (not a number) is not valid.

```go
package main

import (
	"errors"
	"fmt"
	"math"

	paraxial "ricemath.com/paraxial"
)

func main() {
	_, err := paraxial.Propagation(math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, paraxial.ErrInvalidInput))
	var detail *paraxial.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
field: distance; reason: must be finite
error: invalid input distance: must be finite
```

## Functions

The package has 49 computing functions and five constructors.
In the signatures below, `T` means `float32`, `float64`, or a named type based on either one.
Each name in the table links to its section.

| Name | Use |
|---|---|
| [`Propagation`](#propagation) | Gives the matrix for light that travels through free space. |
| [`ThinLens`](#thinlens) | Gives the matrix for a thin lens. |
| [`CurvedMirror`](#curvedmirror) | Gives the matrix for a curved mirror, drawn as if the light goes straight on. |
| [`CurvedInterface`](#curvedinterface) | Gives the matrix for one curved surface between two materials. |
| [`Compose`](#compose) | Joins two matrices into one. |
| [`GrinMedium`](#grinmedium) | Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. |
| [`MatrixPower`](#matrixpower) | Repeats the same system many times. |
| [`SystemMatrix`](#systemmatrix) | Joins a list of parts into one matrix. |
| [`TraceRay`](#traceray) | Follows one ray through a system. |
| [`RealRefract`](#realrefract) | Bends one ray at a curved surface with the exact law of refraction. |
| [`RealTransfer`](#realtransfer) | Moves one ray straight through free space with no small-angle rule. |
| [`Determinant`](#determinant) | Gives a check number for a matrix. |
| [`RayleighRange`](#rayleighrange) | Tells you how far a laser beam stays narrow after its waist. |
| [`BeamRadius`](#beamradius) | Tells you how wide a laser beam is at a given distance from its waist. |
| [`WavefrontCurvature`](#wavefrontcurvature) | Tells you how much the wave front of a beam bends at a given distance from the waist. |
| [`GouyPhase`](#gouyphase) | Tells you the extra phase that a beam gets on its way through the waist. |
| [`DivergenceHalfAngle`](#divergencehalfangle) | Tells you how fast a laser beam spreads out far from its waist. |
| [`WaistFromBeam`](#waistfrombeam) | Finds the waist of a beam when you know its radius and wave front curvature at one place. |
| [`RayleighRangeM2`](#rayleighrangem2) | Works like `rayleigh_range` for a real laser beam that is not perfect. |
| [`DivergenceHalfAngleM2`](#divergencehalfanglem2) | Works like `divergence_half_angle` for a real laser beam that is not perfect. |
| [`GouyPhaseHermiteGauss`](#gouyphasehermitegauss) | Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. |
| [`GouyPhaseLaguerreGauss`](#gouyphaselaguerregauss) | Tells you the Gouy phase of a beam that has a pattern of bright rings. |
| [`HermiteGaussAmplitude`](#hermitegaussamplitude) | Tells you the complex light field of a Hermite-Gauss laser mode at one point. |
| [`HermiteGaussIntensity`](#hermitegaussintensity) | Tells you how bright a Hermite-Gauss laser mode is at one point. |
| [`LaguerreGaussAmplitude`](#laguerregaussamplitude) | Tells you the complex light field of a Laguerre-Gauss laser mode at one point. |
| [`LaguerreGaussIntensity`](#laguerregaussintensity) | Tells you how bright a Laguerre-Gauss laser mode is at one point. |
| [`EllipticalGaussAmplitude`](#ellipticalgaussamplitude) | Tells you the complex light field of a beam that has a different waist and focus on each axis. |
| [`RayleighRangeU`](#rayleighrangeu) | Gives the Rayleigh range of `RayleighRange` with the uncertainty of each input. |
| [`RayleighRangePropagate`](#rayleighrangepropagate) | Gives the Rayleigh range of `RayleighRange` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`BeamRadiusU`](#beamradiusu) | Gives the beam radius of `BeamRadius` with the uncertainty of each input. |
| [`BeamRadiusPropagate`](#beamradiuspropagate) | Gives the beam radius of `BeamRadius` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`WavefrontCurvatureU`](#wavefrontcurvatureu) | Gives the wave front curvature of `WavefrontCurvature` with the uncertainty of each input. |
| [`WavefrontCurvaturePropagate`](#wavefrontcurvaturepropagate) | Gives the wave front curvature of `WavefrontCurvature` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`GouyPhaseU`](#gouyphaseu) | Gives the Gouy phase in radians of `GouyPhase` with the uncertainty of each input. |
| [`GouyPhasePropagate`](#gouyphasepropagate) | Gives the Gouy phase in radians of `GouyPhase` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`DivergenceHalfAngleU`](#divergencehalfangleu) | Gives the half angle in radians of `DivergenceHalfAngle` with the uncertainty of each input. |
| [`DivergenceHalfAnglePropagate`](#divergencehalfanglepropagate) | Gives the half angle in radians of `DivergenceHalfAngle` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`RayleighRangeM2U`](#rayleighrangem2u) | Gives the Rayleigh range of `RayleighRangeM2` with the uncertainty of each input. |
| [`RayleighRangeM2Propagate`](#rayleighrangem2propagate) | Gives the Rayleigh range of `RayleighRangeM2` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`DivergenceHalfAngleM2U`](#divergencehalfanglem2u) | Gives the half angle in radians of `DivergenceHalfAngleM2` with the uncertainty of each input. |
| [`DivergenceHalfAngleM2Propagate`](#divergencehalfanglem2propagate) | Gives the half angle in radians of `DivergenceHalfAngleM2` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`GouyPhaseHermiteGaussU`](#gouyphasehermitegaussu) | Gives the Gouy phase in radians of `GouyPhaseHermiteGauss` with the uncertainty of each input. |
| [`GouyPhaseHermiteGaussPropagate`](#gouyphasehermitegausspropagate) | Gives the Gouy phase in radians of `GouyPhaseHermiteGauss` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`GouyPhaseLaguerreGaussU`](#gouyphaselaguerregaussu) | Gives the Gouy phase in radians of `GouyPhaseLaguerreGauss` with the uncertainty of each input. |
| [`GouyPhaseLaguerreGaussPropagate`](#gouyphaselaguerregausspropagate) | Gives the Gouy phase in radians of `GouyPhaseLaguerreGauss` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`WaistFromBeamU`](#waistfrombeamu) | Gives the radius and the position of the waist of `WaistFromBeam` with the uncertainty of each input. |
| [`WaistFromBeamPropagate`](#waistfrombeampropagate) | Gives the radius and the position of the waist of `WaistFromBeam` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`TransformQ`](#transformq) | Tells you how a lens system changes a laser beam. |
| [`WaistAfterSystem`](#waistaftersystem) | Tells you where a beam focuses and how wide the new waist is after a lens system. |
| [`NewMeasured`](#newmeasured) | Makes a measured number: a value with its standard deviation. |
| [`Exact`](#exact) | Makes a measured number that has no uncertainty. |
| [`Propagate`](#propagate) | Gives the standard deviation of a result from its gradient and the uncertainty of each input. |
| [`PropagateSeams`](#propagateseams) | Does the same for results that change form at a seam, and takes all sides of a seam that is near. |
| [`ModeOverlap`](#modeoverlap) | Tells you how well two beams fit each other. |
| [`ModeMatchingDistances`](#modematchingdistances) | Tells you where to put a lens so that one beam waist is turned into another. |
| [`GParameter`](#gparameter) | Gives the g number of one mirror of a cavity. |
| [`CavityWaist`](#cavitywaist) | Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. |
| [`MirrorSpotRadii`](#mirrorspotradii) | Tells you how wide the beam is on each mirror of a cavity. |
| [`GouyPhaseOnePass`](#gouyphaseonepass) | Tells you the extra phase of the beam on one trip from one mirror to the other. |
| [`RoundTripStability`](#roundtripstability) | Tells you if a cavity is stable when you know the matrix of one round trip. |
| [`RoundTripQ`](#roundtripq) | Finds the beam that repeats itself after one round trip. |
| [`RoundTripGouy`](#roundtripgouy) | Tells you the Gouy phase of one full round trip. |
| [`ThickLensMatrix`](#thicklensmatrix) | Gives the matrix for a lens that has a real thickness. |
| [`ThickLensFocalLength`](#thicklensfocallength) | Tells you the focal length of a lens that has a real thickness. |
| [`ThinLensImage`](#thinlensimage) | Tells you where a thin lens makes the image of an object and how much it enlarges it. |
| [`AbbeNumber`](#abbenumber) | Tells you how much the colour of the light changes the index of a glass. |
| [`PartialDispersion`](#partialdispersion) | Tells you how a glass changes the index between two chosen colours, compared with the whole spread. |
| [`AxialColour`](#axialcolour) | Tells you how far the focus of a single lens moves between colours. |
| [`AchromatPowers`](#achromatpowers) | Splits the power of a lens pair so that two colours focus at the same point. |
| [`SecondarySpectrum`](#secondaryspectrum) | Tells you the colour error that stays in a doublet after two colours are joined. |
| [`NewCardinalPoints`](#newcardinalpoints) | Finds the special points of a lens system: the focal points, the principal points and the nodal points. |
| [`SystemImage`](#systemimage) | Tells you where a whole system makes the image of an object. |
| [`MatrixFromCardinal`](#matrixfromcardinal) | Builds the matrix of a system from its power and principal points. |
| [`SurfaceSeidel`](#surfaceseidel) | Tells you how much one curved surface adds to each of the five main image errors. |
| [`SystemSeidel`](#systemseidel) | Tells you the five main image errors of a whole system of surfaces. |
| [`StopShiftSeidel`](#stopshiftseidel) | Tells you how the five image errors change when you move the aperture stop. |
| [`ThinLensSeidel`](#thinlensseidel) | Tells you the five main image errors of one thin lens. |
| [`BestFormShape`](#bestformshape) | Tells you the lens shape that gives the least spherical error. |
| [`NewRayMatrix`](#newraymatrix) | Make a ray matrix. |
| [`RayMatrixIdentity`](#raymatrixidentity) | Make a matrix that leaves a ray unchanged. |
| [`NewRay`](#newray) | Make a ray. |
| [`NewComplex`](#newcomplex) | Make a complex number. |
| [`NewWaist`](#newwaist) | Make a beam waist. |
| [`AbbeNumberU`](#abbenumberu) | Gives the Abbe number of `AbbeNumber` with the uncertainty of each input. |
| [`AbbeNumberPropagate`](#abbenumberpropagate) | Gives the Abbe number of `AbbeNumber` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`AchromatPowersU`](#achromatpowersu) | Gives the two powers of an achromatic pair of `AchromatPowers` with the uncertainty of each input. |
| [`AchromatPowersPropagate`](#achromatpowerspropagate) | Gives the two powers of an achromatic pair of `AchromatPowers` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`AxialColourU`](#axialcolouru) | Gives the axial colour shift of `AxialColour` with the uncertainty of each input. |
| [`AxialColourPropagate`](#axialcolourpropagate) | Gives the axial colour shift of `AxialColour` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`BestFormShapeU`](#bestformshapeu) | Gives the best form shape of a lens of `BestFormShape` with the uncertainty of each input. |
| [`BestFormShapePropagate`](#bestformshapepropagate) | Gives the best form shape of a lens of `BestFormShape` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`CavityWaistU`](#cavitywaistu) | Gives the waist radius and position of a cavity of `CavityWaist` with the uncertainty of each input. |
| [`CavityWaistPropagate`](#cavitywaistpropagate) | Gives the waist radius and position of a cavity of `CavityWaist` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`CurvedInterfaceU`](#curvedinterfaceu) | Gives the ray matrix of a curved interface of `CurvedInterface` with the uncertainty of each input. |
| [`CurvedInterfacePropagate`](#curvedinterfacepropagate) | Gives the ray matrix of a curved interface of `CurvedInterface` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`CurvedMirrorU`](#curvedmirroru) | Gives the ray matrix of a curved mirror of `CurvedMirror` with the uncertainty of each input. |
| [`CurvedMirrorPropagate`](#curvedmirrorpropagate) | Gives the ray matrix of a curved mirror of `CurvedMirror` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`GParameterU`](#gparameteru) | Gives the g parameter of a mirror of `GParameter` with the uncertainty of each input. |
| [`GParameterPropagate`](#gparameterpropagate) | Gives the g parameter of a mirror of `GParameter` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`GouyPhaseOnePassU`](#gouyphaseonepassu) | Gives the Gouy phase of one pass of `GouyPhaseOnePass` with the uncertainty of each input. |
| [`GouyPhaseOnePassPropagate`](#gouyphaseonepasspropagate) | Gives the Gouy phase of one pass of `GouyPhaseOnePass` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`GrinMediumU`](#grinmediumu) | Gives the ray matrix of a graded index medium of `GrinMedium` with the uncertainty of each input. |
| [`GrinMediumPropagate`](#grinmediumpropagate) | Gives the ray matrix of a graded index medium of `GrinMedium` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`ComposeU`](#composeu) | Gives the product of two ray matrices of `Compose` with the uncertainty of each input. |
| [`ComposePropagate`](#composepropagate) | Gives the product of two ray matrices of `Compose` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`DeterminantU`](#determinantu) | Gives the determinant of a ray matrix of `Determinant` with the uncertainty of each input. |
| [`DeterminantPropagate`](#determinantpropagate) | Gives the determinant of a ray matrix of `Determinant` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`PropagationU`](#propagationu) | Gives the free propagation matrix of `Propagation` with the uncertainty of each input. |
| [`PropagationPropagate`](#propagationpropagate) | Gives the free propagation matrix of `Propagation` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`ThinLensU`](#thinlensu) | Gives the thin lens matrix of `ThinLens` with the uncertainty of each input. |
| [`ThinLensPropagate`](#thinlenspropagate) | Gives the thin lens matrix of `ThinLens` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`RealTransferU`](#realtransferu) | Gives the real ray after a transfer of `RealTransfer` with the uncertainty of each input. |
| [`RealTransferPropagate`](#realtransferpropagate) | Gives the real ray after a transfer of `RealTransfer` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`TraceRayU`](#tracerayu) | Gives the ray after a ray matrix of `TraceRay` with the uncertainty of each input. |
| [`TraceRayPropagate`](#traceraypropagate) | Gives the ray after a ray matrix of `TraceRay` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`MatrixPowerU`](#matrixpoweru) | Gives a power of a ray matrix of `MatrixPower` with the uncertainty of each input. |
| [`MatrixPowerPropagate`](#matrixpowerpropagate) | Gives a power of a ray matrix of `MatrixPower` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`ThickLensMatrixU`](#thicklensmatrixu) | Gives the ray matrix of a thick lens of `ThickLensMatrix` with the uncertainty of each input. |
| [`ThickLensMatrixPropagate`](#thicklensmatrixpropagate) | Gives the ray matrix of a thick lens of `ThickLensMatrix` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`ThickLensFocalLengthU`](#thicklensfocallengthu) | Gives the focal length of a thick lens of `ThickLensFocalLength` with the uncertainty of each input. |
| [`ThickLensFocalLengthPropagate`](#thicklensfocallengthpropagate) | Gives the focal length of a thick lens of `ThickLensFocalLength` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`ThinLensImageU`](#thinlensimageu) | Gives the image of a thin lens of `ThinLensImage` with the uncertainty of each input. |
| [`ThinLensImagePropagate`](#thinlensimagepropagate) | Gives the image of a thin lens of `ThinLensImage` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`SecondarySpectrumU`](#secondaryspectrumu) | Gives the secondary spectrum of `SecondarySpectrum` with the uncertainty of each input. |
| [`SecondarySpectrumPropagate`](#secondaryspectrumpropagate) | Gives the secondary spectrum of `SecondarySpectrum` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`SystemImageU`](#systemimageu) | Gives the image distance and magnification of a system of `SystemImage` with the uncertainty of each input. |
| [`SystemImagePropagate`](#systemimagepropagate) | Gives the image distance and magnification of a system of `SystemImage` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`CardinalPointsU`](#cardinalpointsu) | Gives the seven cardinal quantities of a system of `CardinalPoints` with the uncertainty of each input. |
| [`CardinalPointsPropagate`](#cardinalpointspropagate) | Gives the seven cardinal quantities of a system of `CardinalPoints` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`MatrixFromCardinalU`](#matrixfromcardinalu) | Gives the ray matrix of a system from its power and principal points of `MatrixFromCardinal` with the uncertainty of each input. |
| [`MatrixFromCardinalPropagate`](#matrixfromcardinalpropagate) | Gives the ray matrix of a system from its power and principal points of `MatrixFromCardinal` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`MirrorSpotRadiiU`](#mirrorspotradiiu) | Gives the spot radii on the two mirrors of `MirrorSpotRadii` with the uncertainty of each input. |
| [`MirrorSpotRadiiPropagate`](#mirrorspotradiipropagate) | Gives the spot radii on the two mirrors of `MirrorSpotRadii` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`ModeMatchingDistancesU`](#modematchingdistancesu) | Gives the lens distances for mode matching of `ModeMatchingDistances` with the uncertainty of each input. |
| [`ModeMatchingDistancesPropagate`](#modematchingdistancespropagate) | Gives the lens distances for mode matching of `ModeMatchingDistances` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`PartialDispersionU`](#partialdispersionu) | Gives the partial dispersion of `PartialDispersion` with the uncertainty of each input. |
| [`PartialDispersionPropagate`](#partialdispersionpropagate) | Gives the partial dispersion of `PartialDispersion` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`RealRefractU`](#realrefractu) | Gives the refracted real ray of `RealRefract` with the uncertainty of each input. |
| [`RealRefractPropagate`](#realrefractpropagate) | Gives the refracted real ray of `RealRefract` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`SurfaceSeidelU`](#surfaceseidelu) | Gives the Seidel sums of one refracting surface of `SurfaceSeidel` with the uncertainty of each input. |
| [`SurfaceSeidelPropagate`](#surfaceseidelpropagate) | Gives the Seidel sums of one refracting surface of `SurfaceSeidel` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`StopShiftSeidelU`](#stopshiftseidelu) | Gives the Seidel sums after a stop shift of `StopShiftSeidel` with the uncertainty of each input. |
| [`StopShiftSeidelPropagate`](#stopshiftseidelpropagate) | Gives the Seidel sums after a stop shift of `StopShiftSeidel` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`ThinLensSeidelU`](#thinlensseidelu) | Gives the Seidel sums of a thin lens with its stop at the lens of `ThinLensSeidel` with the uncertainty of each input. |
| [`ThinLensSeidelPropagate`](#thinlensseidelpropagate) | Gives the Seidel sums of a thin lens with its stop at the lens of `ThinLensSeidel` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`WaistAfterSystemU`](#waistaftersystemu) | Gives the output waist of `WaistAfterSystem` with the uncertainty of each input. |
| [`WaistAfterSystemPropagate`](#waistaftersystempropagate) | Gives the output waist of `WaistAfterSystem` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`TransformQU`](#transformqu) | Gives the new q of `TransformQ` with the uncertainty of each input. |
| [`TransformQPropagate`](#transformqpropagate) | Gives the new q of `TransformQ` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`ModeOverlapU`](#modeoverlapu) | Gives the power coupling of `ModeOverlap` with the uncertainty of each input. |
| [`ModeOverlapPropagate`](#modeoverlappropagate) | Gives the power coupling of `ModeOverlap` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`RoundTripQU`](#roundtripqu) | Gives the beam parameter of the cavity mode of `RoundTripQ` with the uncertainty of each input. |
| [`RoundTripQPropagate`](#roundtripqpropagate) | Gives the beam parameter of the cavity mode of `RoundTripQ` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`RoundTripGouyU`](#roundtripgouyu) | Gives the round-trip Gouy phase of `RoundTripGouy` with the uncertainty of each input. |
| [`RoundTripGouyPropagate`](#roundtripgouypropagate) | Gives the round-trip Gouy phase of `RoundTripGouy` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |
| [`RoundTripStabilityU`](#roundtripstabilityu) | Gives the stability number of `RoundTripStability` with the uncertainty of each input. |
| [`RoundTripStabilityPropagate`](#roundtripstabilitypropagate) | Gives the stability number of `RoundTripStability` with the uncertainty of each input, and the full gradient with an optional correlation matrix. |

Words to know:

- **Paraxial:** describes light rays that stay close to the main line of the system and make only small angles with it.
- **Optical axis:** the straight line through the centre of the lenses and mirrors.
- **Ray:** one line of light. Here it has a height above the axis and a slope.
- **Ray matrix (ABCD matrix):** a table of four numbers that tells how an optical part changes the height and slope of a ray.
- **Curvature:** one divided by the radius of a curved surface. A flat surface has curvature 0.
- **Refractive index:** a number that tells how much a material slows light. Vacuum has index 1.
- **Waist:** the narrowest place of a beam.
- **Rayleigh range:** the distance from the waist over which the beam area doubles.
- **q parameter:** one complex number that holds both the position and the size of a beam. Its real part is the distance from the waist. Its positive imaginary part is the Rayleigh range.
- **Gaussian beam:** a beam with its greatest brightness at the centre. Its radius is measured where brightness is 1/e^2 of the centre value.
- **Gouy phase:** the extra phase shift that a beam gets near its waist.
- **M squared (M2):** a beam quality number of at least 1. A value of 1 describes an ideal Gaussian beam.
- **Radian:** an angle unit. A half turn is about 3.14159 radians.
- **Focal length:** the distance from a lens to the point where parallel light meets.
- **Principal and nodal points:** special axis points used to describe a thick optical system.
- **Aperture stop:** the opening that limits the rays through a system.
- **Cavity:** a space between two mirrors that traps light.
- **Abbe number:** a number that tells how much the index of a glass changes with colour.
- **Seidel sums:** five numbers that tell how large the main image errors (aberrations) of an optical surface are.

Choose one length unit for wavelengths, distances, ray heights, beam radii, q components, cardinal coordinates and Seidel sums.
All examples below use metres.
The glass indices and dispersion values are example inputs, not a glass catalogue.
Use values for your own material and wavelengths.

To run a function example, copy its code into `func main()` in the first Quick start program.
Keep the `fmt` and `paraxial` imports.
Each example uses `float64`.
Use `errors.Is` to check the sentinel and `errors.As` to read the details; see [Errors](#errors).
A printed struct lists its fields in the order stated in **Result**.

A paraxial ray uses a small angle in radians for its slope.
A real ray uses the tangent of its angle, which has no unit.
Curvature is positive when the centre of a refracting sphere is after the surface.
A concave cavity mirror has positive curvature.
Mirror matrices use an unfolded path: the reflected light continues along the positive axis.

### `Propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:** `func Propagation[T Float](distance T) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `T` (`float32` or `float64`) | length | length of the gap | Any finite number. A negative number moves the ray backward. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `distance` is not finite. Correct the named input to meet the limits above.

**Example:**

```go
m, err := paraxial.Propagation(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0.5 0 1}
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### `ThinLens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:** `func ThinLens[T Float](focalLength T) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` (`float32` or `float64`) | length | focal length | Any finite number except 0. A negative number is a diverging lens. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `focalLength` is not finite or is 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
m, err := paraxial.ThinLens(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0 -10 1}
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### `CurvedMirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:** `func CurvedMirror[T Float](curvature T) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` (`float32` or `float64`) | 1 / length | one divided by the mirror radius | Any finite number. 0 is a flat mirror. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `curvature` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
m, err := paraxial.CurvedMirror(2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0 -4 1}
```

**Method:** The slope changes by minus two times the curvature times the height.

### `CurvedInterface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:** `func CurvedInterface[T Float](curvature, indexBefore, indexAfter T) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` (`float32` or `float64`) | 1 / length | one divided by the radius | Any finite number. 0 is flat. |
| `indexBefore` | `T` (`float32` or `float64`) | none | refractive index in front of the surface | Finite and above 0. |
| `indexAfter` | `T` (`float32` or `float64`) | none | refractive index behind the surface | Finite and above 0. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `curvature` is not finite, or either index is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
m, err := paraxial.CurvedInterface(10.0, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0 -3.33333 0.666667}
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### `Compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:** `func Compose[T Float](second, first RayMatrix[T]) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of the part that light meets second | Finite fields. |
| `first` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of the part that light meets first | All elements are finite. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any element of `second` or `first` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
second := paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0)
first := paraxial.NewRayMatrix(1.0, 0.5, 0.0, 1.0)
m, err := paraxial.Compose(second, first)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0.5 -10 -4}
```

**Method:** The two matrices are multiplied, with `second` on the left.

### `GrinMedium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:** `func GrinMedium[T Float](length, gradient T) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` (`float32` or `float64`) | length | length of the rod | Finite. |
| `gradient` | `T` (`float32` or `float64`) | 1 / length | strength of the index change | Finite and at least 0. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `length` or `gradient` is not finite, or `gradient` is negative. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
m, err := paraxial.GrinMedium(0.1, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{0.921061 0.0973546 -1.55767 0.921061}
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### `MatrixPower`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Call:** `func MatrixPower[T Float](m RayMatrix[T], n uint32) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of one pass, with finite elements | Finite fields. |
| `n` | `uint32` | none | the number of passes, a whole number of 0 or more | 0 to 4,294,967,295. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any element of `m` is not finite, even when `n` is 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.5, 0.0, 1.0)
p, err := paraxial.MatrixPower(m, 3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", p)
```

```text
{1 1.5 0 1}
```

**Method:** Binary exponentiation calculates the matrix power by repeated squaring.

### `SystemMatrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:** `func SystemMatrix[T Float](elements []RayMatrix[T]) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `[]RayMatrix[T]` | A, D: none; B: length; C: 1 / length | a list of matrices in the order that the light meets them | Each element is finite. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any matrix element in `elements` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
elements := []paraxial.RayMatrix[float64]{
	paraxial.NewRayMatrix(1.0, 0.2, 0.0, 1.0),
	paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0),
}
m, err := paraxial.SystemMatrix(elements)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0.2 -10 -1}
```

**Method:** The matrices are multiplied in order, with the first part on the right.

### `TraceRay`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:** `func TraceRay[T Float](m RayMatrix[T], ray Ray[T]) (Ray[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix, with finite elements | Finite fields. |
| `ray` | `Ray[T]` | height: length; slope: radians | the start height, in your length unit, and the start slope, in radians | Both are finite. |

**Result:** Type: `Ray[T]`, then an `error`. A ray with the new height and slope. The `Ray[T]` is a struct. `Height` is a length. `Slope` is the small ray angle in radians.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any field of `m` or `ray` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.2, -10.0, -1.0)
r, err := paraxial.TraceRay(m, paraxial.NewRay(0.001, 0.01))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
{0.003 -0.02}
```

**Method:** The matrix is multiplied by the height and slope of the ray.

### `RealRefract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:** `func RealRefract[T Float](curvature, indexBefore, indexAfter T, ray Ray[T]) (Ray[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` (`float32` or `float64`) | 1 / length | one divided by the radius | Finite. |
| `indexBefore` | `T` (`float32` or `float64`) | none | index before the surface | Finite and above 0. |
| `indexAfter` | `T` (`float32` or `float64`) | none | index after the surface | Finite and above 0. |
| `ray` | `Ray[T]` | height: length; slope: none | the height and the tangent of the slope angle | Both are finite. |

**Result:** Type: `Ray[T]`, then an `error`. A ray after the surface. The `Ray[T]` is a struct. `Height` is a length. `Slope` is the tangent of the ray angle, with no unit.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `curvature` or either ray field is not finite, or either index is not finite or is at most 0. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when the ray misses the near side of the sphere, total internal reflection occurs, the incident or refracted ray does not travel forwards, or a result is not finite. Reduce the height or angle, or change the indices to permit forward refraction.

**Example:**

```go
r, err := paraxial.RealRefract(2.0, 1.0, 1.5, paraxial.NewRay(0.01, 0.0))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
{0.0100007 -0.0066677}
```

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### `RealTransfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:** `func RealTransfer[T Float](distance T, ray Ray[T]) (Ray[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `T` (`float32` or `float64`) | length | length of the gap | Finite. |
| `ray` | `Ray[T]` | height: length; slope: none | the height and the tangent of the slope angle | Both are finite. |

**Result:** Type: `Ray[T]`, then an `error`. A ray at the end of the gap. The `Ray[T]` is a struct. `Height` is a length. `Slope` is the tangent of the ray angle, with no unit.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `distance` or either ray field is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
r, err := paraxial.RealTransfer(0.1, paraxial.NewRay(0.01, 0.05))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
{0.015 0.05}
```

**Method:** The height grows by the tangent of the slope times the distance.

### `Determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:** `func Determinant[T Float](m RayMatrix[T]) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | a matrix with finite elements | Finite fields. |

**Result:** Type: `T`, then an `error`. The determinant `A*D-B*C`, with no unit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any element of `m` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
m := paraxial.NewRayMatrix(2.0, 1.0, 1.0, 1.0)
d, err := paraxial.Determinant(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", d)
```

```text
1
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### `RayleighRange`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:** `func RayleighRange[T Float](waistRadius, wavelength, index T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` (`float32` or `float64`) | length | radius of the waist | Finite and above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | refractive index of the medium | Finite and above 0. |

**Result:** Type: `T`, then an `error`. The Rayleigh range, in your length unit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any input is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
r, err := paraxial.RayleighRange(0.001, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
2.95262
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### `BeamRadius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:** `func BeamRadius[T Float](waistRadius, rayleighRange, z T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` (`float32` or `float64`) | length | radius at the waist | Finite and above 0. |
| `rayleighRange` | `T` (`float32` or `float64`) | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. Positive is after the waist. |

**Result:** Type: `T`, then an `error`. The beam radius at `z`, in your length unit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `waistRadius` or `rayleighRange` is not finite or is at most 0, or `z` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
w, err := paraxial.BeamRadius(0.001, 2.95, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
```

```text
0.00142625
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### `WavefrontCurvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:** `func WavefrontCurvature[T Float](rayleighRange, z T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` (`float32` or `float64`) | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. |

**Result:** Type: `T`, then an `error`. The curvature, in 1 per your length unit. It is 0 at the waist. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `rayleighRange` is not finite or is at most 0, or `z` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
c, err := paraxial.WavefrontCurvature(2.95, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", c)
```

```text
0.169468
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### `GouyPhase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:** `func GouyPhase[T Float](rayleighRange, z T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` (`float32` or `float64`) | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. |

**Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `rayleighRange` is not finite or is at most 0, or `z` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
g, err := paraxial.GouyPhase(2.95, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
0.793801
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### `DivergenceHalfAngle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:** `func DivergenceHalfAngle[T Float](waistRadius, wavelength, index T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` (`float32` or `float64`) | length | radius of the waist | Finite and above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | refractive index | Finite and above 0. |

**Result:** Type: `T`, then an `error`. The half angle, in radians. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any input is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
t, err := paraxial.DivergenceHalfAngle(0.001, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", t)
```

```text
0.000338682
```

**Method:** The wavelength divided by pi, the index and the waist radius.

### `WaistFromBeam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:** `func WaistFromBeam[T Float](beamRadius, curvature, wavelength, index T) (Waist[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beamRadius` | `T` (`float32` or `float64`) | length | radius at the measured place | Finite and above 0. |
| `curvature` | `T` (`float32` or `float64`) | 1 / length | wave front curvature there | Finite. |
| `wavelength` | `T` (`float32` or `float64`) | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | refractive index | Finite and above 0. |

**Result:** Type: `Waist[T]`, then an `error`. A waist: its radius and its distance from the measured place. The `Waist[T]` is a struct. `Radius` is the beam radius at the waist, a length. `Position` is the signed distance from the measurement plane to the waist. A negative value puts the waist before that plane.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `beamRadius`, `wavelength`, or `index` is not finite or is at most 0, or `curvature` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
w, err := paraxial.WaistFromBeam(0.0012, 0.4, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
```

```text
{0.000608235 -1.85773}
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### `RayleighRangeM2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `func RayleighRangeM2[T Float](waistRadius, wavelength, index, m2 T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` (`float32` or `float64`) | length | radius of the waist | Finite and above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | refractive index | Finite and above 0. |
| `m2` | `T` (`float32` or `float64`) | none | the M squared value | Finite and at least 1. |

**Result:** Type: `T`, then an `error`. The Rayleigh range, in your length unit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when a radius, wavelength, or index is not finite or is at most 0, or `m2` is not finite or is below 1. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
r, err := paraxial.RayleighRangeM2(0.001, 1.064e-6, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
1.96842
```

**Method:** The ideal Rayleigh range divided by `m2`.

### `DivergenceHalfAngleM2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `func DivergenceHalfAngleM2[T Float](waistRadius, wavelength, index, m2 T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` (`float32` or `float64`) | length | radius of the waist | Finite and above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | refractive index | Finite and above 0. |
| `m2` | `T` (`float32` or `float64`) | none | the M squared value | Finite and at least 1. |

**Result:** Type: `T`, then an `error`. The half angle, in radians. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when a radius, wavelength, or index is not finite or is at most 0, or `m2` is not finite or is below 1. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
t, err := paraxial.DivergenceHalfAngleM2(0.001, 1.064e-6, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", t)
```

```text
0.000508023
```

**Method:** The ideal half angle times `m2`.

### `GouyPhaseHermiteGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Call:** `func GouyPhaseHermiteGauss[T Float](rayleighRange, z T, m, n uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` (`float32` or `float64`) | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. |
| `m` | `uint32` | none | mode number across, a whole number of 0 or more | 0 to 4,294,967,295. |
| `n` | `uint32` | none | mode number up and down, a whole number of 0 or more | 0 to 4,294,967,295. |

**Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `rayleighRange` is not finite or is at most 0, or `z` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
g, err := paraxial.GouyPhaseHermiteGauss(2.95, 3.0, 1, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
3.17521
```

**Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.

### `GouyPhaseLaguerreGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Call:** `func GouyPhaseLaguerreGauss[T Float](rayleighRange, z T, p uint32, l int32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` (`float32` or `float64`) | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. |
| `p` | `uint32` | none | ring number, a whole number of 0 or more | 0 to 4,294,967,295. |
| `l` | `int32` | none | twist number, any whole number | -2,147,483,648 to 2,147,483,647. |

**Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `rayleighRange` is not finite or is at most 0, or `z` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
g, err := paraxial.GouyPhaseLaguerreGauss(2.95, 3.0, 1, -2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
3.96901
```

**Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.

### `HermiteGaussAmplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**Call:** `func HermiteGaussAmplitude[T Float](l, m uint32, x, y, z, waistRadius, wavelength, index T) (Complex[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `uint32` | none | mode order across | 0 to 10,000. |
| `m` | `uint32` | none | mode order up and down | 0 to 10,000. |
| `x, y` | `T` (`float32` or `float64`) | length | transverse offsets | Finite. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. |
| `waistRadius` | `T` (`float32` or `float64`) | length | the 1/e^2 intensity radius of the waist | Finite and above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | the vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | the refractive index | Finite and above 0. |

**Result:** Type: `Complex[T]`, then an `error`. The real and imaginary part of the field, in 1 per length unit. The total power over a plane is 1.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when an order is above 10,000, `x`, `y` or `z` is not finite, or `waistRadius`, `wavelength` or `index` is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when the result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
a, err := paraxial.HermiteGaussAmplitude(1, 0, 0.0005, 0.0, 0.0, 1e-3, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", a.Re, a.Im)
```

```text
621.393 0
```

**Method:** A recurrence on scaled Hermite polynomials. The time factor is exp(-i k z) with the plane wave left out, so the Gouy phase is plus.

### `HermiteGaussIntensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**Call:** `func HermiteGaussIntensity[T Float](l, m uint32, x, y, z, waistRadius, wavelength, index T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `uint32` | none | mode order across | 0 to 10,000. |
| `m` | `uint32` | none | mode order up and down | 0 to 10,000. |
| `x, y` | `T` (`float32` or `float64`) | length | transverse offsets | Finite. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. |
| `waistRadius` | `T` (`float32` or `float64`) | length | the 1/e^2 intensity radius of the waist | Finite and above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | the vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | the refractive index | Finite and above 0. |

**Result:** Type: `T`, then an `error`. The intensity, in 1 per length unit squared.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when an order is above 10,000, `x`, `y` or `z` is not finite, or `waistRadius`, `wavelength` or `index` is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when the result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
i, err := paraxial.HermiteGaussIntensity(0, 0, 0.0, 0.0, 0.0, 1e-3, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", i)
```

```text
636620
```

**Method:** The square of the size of the field of `HermiteGaussAmplitude`.

### `LaguerreGaussAmplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**Call:** `func LaguerreGaussAmplitude[T Float](p uint32, l int32, r, phi, z, waistRadius, wavelength, index T) (Complex[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint32` | none | radial order | 0 to 10,000. |
| `l` | `int32` | none | signed azimuthal order | -10,000 to 10,000. |
| `r` | `T` (`float32` or `float64`) | length | radius | Finite and 0 or more. |
| `phi` | `T` (`float32` or `float64`) | radian | angle | Finite. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. |
| `waistRadius` | `T` (`float32` or `float64`) | length | the 1/e^2 intensity radius of the waist | Finite and above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | the vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | the refractive index | Finite and above 0. |

**Result:** Type: `Complex[T]`, then an `error`. The real and imaginary part of the field, in 1 per length unit. The total power over a plane is 1.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when an order is above 10,000, `r` is not finite or is below 0, `phi` or `z` is not finite, or `waistRadius`, `wavelength` or `index` is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when the result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
b, err := paraxial.LaguerreGaussAmplitude(1, 2, 0.0005, 0.3, 0.2, 1e-3, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", b.Re, b.Im)
```

```text
301.844 -92.7005
```

**Method:** A recurrence on scaled Laguerre polynomials. Same sign rule as `HermiteGaussAmplitude`; the Gouy phase is plus (2 p + |l| + 1) times atan(z / zR).

### `LaguerreGaussIntensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**Call:** `func LaguerreGaussIntensity[T Float](p uint32, l int32, r, phi, z, waistRadius, wavelength, index T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint32` | none | radial order | 0 to 10,000. |
| `l` | `int32` | none | signed azimuthal order | -10,000 to 10,000. |
| `r` | `T` (`float32` or `float64`) | length | radius | Finite and 0 or more. |
| `phi` | `T` (`float32` or `float64`) | radian | angle | Finite. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. |
| `waistRadius` | `T` (`float32` or `float64`) | length | the 1/e^2 intensity radius of the waist | Finite and above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | the vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | the refractive index | Finite and above 0. |

**Result:** Type: `T`, then an `error`. The intensity, in 1 per length unit squared.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when an order is above 10,000, `r` is not finite or is below 0, `phi` or `z` is not finite, or `waistRadius`, `wavelength` or `index` is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when the result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
j, err := paraxial.LaguerreGaussIntensity(1, 2, 0.0005, 0.3, 0.2, 1e-3, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", j)
```

```text
99703.3
```

**Method:** The square of the size of the field of `LaguerreGaussAmplitude`.

### `EllipticalGaussAmplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**Call:** `func EllipticalGaussAmplitude[T Float](x, y, z, waistX, waistY, z0X, z0Y, wavelength, index T) (Complex[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, y` | `T` (`float32` or `float64`) | length | transverse offsets | Finite. |
| `z` | `T` (`float32` or `float64`) | length | distance from the waist | Finite. |
| `waistX, waistY` | `T` (`float32` or `float64`) | length | 1/e^2 intensity radius on each axis | Finite and above 0. |
| `z0X, z0Y` | `T` (`float32` or `float64`) | length | focus position on each axis | Finite. |
| `wavelength` | `T` (`float32` or `float64`) | length | the vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | the refractive index | Finite and above 0. |

**Result:** Type: `Complex[T]`, then an `error`. The real and imaginary part of the field, in 1 per length unit. The total power over a plane is 1.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `x`, `y`, `z`, `z0X` or `z0Y` is not finite, or a waist, `wavelength` or `index` is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when the result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
c, err := paraxial.EllipticalGaussAmplitude(0.0005, 0.0, 0.2, 1e-3, 2e-3, 0.0, 0.0, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", c.Re, c.Im)
```

```text
439.237 10.4971
```

**Method:** The product of two one-dimensional Gaussian factors, each with half of the Gouy phase.

### `RayleighRangeU`

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func RayleighRangeU[T Float](waistRadius, wavelength, index Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `Measured[T]` | length | radius of the waist | Same as `RayleighRange`. |
| `wavelength` | `Measured[T]` | length | vacuum wavelength | Same as `RayleighRange`. |
| `index` | `Measured[T]` | none | refractive index | Same as `RayleighRange`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `RayleighRange`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RayleighRange` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RayleighRangeU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
2.95262 0.0590525
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RayleighRangePropagate`

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func RayleighRangePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `RayleighRange` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `RayleighRange`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RayleighRange` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RayleighRangePropagate([]float64{0.001, 1.064e-06, 1.0}, []float64{1e-05, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
2.95262 0.0590525
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `BeamRadiusU`

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func BeamRadiusU[T Float](waistRadius, rayleighRange, z Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `Measured[T]` | length | radius of the waist | Same as `BeamRadius`. |
| `rayleighRange` | `Measured[T]` | length | Rayleigh range | Same as `BeamRadius`. |
| `z` | `Measured[T]` | length | distance from the waist | Same as `BeamRadius`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `BeamRadius`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `BeamRadius` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.BeamRadiusU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 2.0, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.00125 1.25e-05
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `BeamRadiusPropagate`

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func BeamRadiusPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `BeamRadius` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `BeamRadius`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `BeamRadius` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.BeamRadiusPropagate([]float64{0.001, 2.0, 1.5}, []float64{1e-05, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.00125 1.25e-05
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `WavefrontCurvatureU`

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func WavefrontCurvatureU[T Float](rayleighRange, z Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `Measured[T]` | length | Rayleigh range | Same as `WavefrontCurvature`. |
| `z` | `Measured[T]` | length | distance from the waist | Same as `WavefrontCurvature`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `WavefrontCurvature`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `WavefrontCurvature` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.WavefrontCurvatureU(paraxial.Measured[float64]{Value: 2.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.24 0.01536
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `WavefrontCurvaturePropagate`

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func WavefrontCurvaturePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `WavefrontCurvature` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `WavefrontCurvature`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `WavefrontCurvature` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.WavefrontCurvaturePropagate([]float64{2.0, 1.5}, []float64{0.1, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.24 0.01536
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GouyPhaseU`

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func GouyPhaseU[T Float](rayleighRange, z Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `Measured[T]` | length | Rayleigh range | Same as `GouyPhase`. |
| `z` | `Measured[T]` | length | distance from the waist | Same as `GouyPhase`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GouyPhase`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GouyPhase` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GouyPhaseU(paraxial.Measured[float64]{Value: 2.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.643501 0.024
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GouyPhasePropagate`

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func GouyPhasePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `GouyPhase` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GouyPhase`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GouyPhase` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GouyPhasePropagate([]float64{2.0, 1.5}, []float64{0.1, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.643501 0.024
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `DivergenceHalfAngleU`

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation. Use it when the inputs are measured.

**Call:** `func DivergenceHalfAngleU[T Float](waistRadius, wavelength, index Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `Measured[T]` | length | radius of the waist | Same as `DivergenceHalfAngle`. |
| `wavelength` | `Measured[T]` | length | vacuum wavelength | Same as `DivergenceHalfAngle`. |
| `index` | `Measured[T]` | none | refractive index | Same as `DivergenceHalfAngle`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `DivergenceHalfAngle`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `DivergenceHalfAngle` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.DivergenceHalfAngleU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.000338682 3.38682e-06
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `DivergenceHalfAnglePropagate`

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func DivergenceHalfAnglePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `DivergenceHalfAngle` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `DivergenceHalfAngle`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `DivergenceHalfAngle` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.DivergenceHalfAnglePropagate([]float64{0.001, 1.064e-06, 1.0}, []float64{1e-05, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.000338682 3.38682e-06
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RayleighRangeM2U`

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation. Use it when the inputs are measured.

**Call:** `func RayleighRangeM2U[T Float](waistRadius, wavelength, index, m2 Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `Measured[T]` | length | radius of the waist | Same as `RayleighRangeM2`. |
| `wavelength` | `Measured[T]` | length | vacuum wavelength | Same as `RayleighRangeM2`. |
| `index` | `Measured[T]` | none | refractive index | Same as `RayleighRangeM2`. |
| `m2` | `Measured[T]` | none | beam quality factor | Same as `RayleighRangeM2`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `RayleighRangeM2`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RayleighRangeM2` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RayleighRangeM2U(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
1.96842 0.0393683
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RayleighRangeM2Propagate`

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func RayleighRangeM2Propagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `RayleighRangeM2` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `RayleighRangeM2`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RayleighRangeM2` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RayleighRangeM2Propagate([]float64{0.001, 1.064e-06, 1.0, 1.5}, []float64{1e-05, 0.0, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
1.96842 0.0393683
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `DivergenceHalfAngleM2U`

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation. Use it when the inputs are measured.

**Call:** `func DivergenceHalfAngleM2U[T Float](waistRadius, wavelength, index, m2 Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `Measured[T]` | length | radius of the waist | Same as `DivergenceHalfAngleM2`. |
| `wavelength` | `Measured[T]` | length | vacuum wavelength | Same as `DivergenceHalfAngleM2`. |
| `index` | `Measured[T]` | none | refractive index | Same as `DivergenceHalfAngleM2`. |
| `m2` | `Measured[T]` | none | beam quality factor | Same as `DivergenceHalfAngleM2`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `DivergenceHalfAngleM2`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `DivergenceHalfAngleM2` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.DivergenceHalfAngleM2U(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.000508023 5.08023e-06
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `DivergenceHalfAngleM2Propagate`

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func DivergenceHalfAngleM2Propagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `DivergenceHalfAngleM2` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `DivergenceHalfAngleM2`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `DivergenceHalfAngleM2` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.DivergenceHalfAngleM2Propagate([]float64{0.001, 1.064e-06, 1.0, 1.5}, []float64{1e-05, 0.0, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.000508023 5.08023e-06
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GouyPhaseHermiteGaussU`

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation. Use it when the inputs are measured.

**Call:** `func GouyPhaseHermiteGaussU[T Float](rayleighRange, z Measured[T], m, n uint32) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `Measured[T]` | length | Rayleigh range | Same as `GouyPhaseHermiteGauss`. |
| `z` | `Measured[T]` | length | distance from the waist | Same as `GouyPhaseHermiteGauss`. |
| `m` | integer | none | exact integer order | Not measured. |
| `n` | integer | none | exact integer order | Not measured. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GouyPhaseHermiteGauss`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GouyPhaseHermiteGauss` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GouyPhaseHermiteGaussU(paraxial.Measured[float64]{Value: 2.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0}, 1, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
2.574 0.096
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GouyPhaseHermiteGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func GouyPhaseHermiteGaussPropagate[T Float](values, stdDevs []T, corr [][]T, m, n uint32) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `GouyPhaseHermiteGauss` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |
| `m` | integer | none | exact integer order | Not measured. |
| `n` | integer | none | exact integer order | Not measured. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GouyPhaseHermiteGauss`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GouyPhaseHermiteGauss` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GouyPhaseHermiteGaussPropagate([]float64{2.0, 1.5}, []float64{0.1, 0.0}, nil, 1, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
2.574 0.096
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GouyPhaseLaguerreGaussU`

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation. Use it when the inputs are measured.

**Call:** `func GouyPhaseLaguerreGaussU[T Float](rayleighRange, z Measured[T], p uint32, l int32) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `Measured[T]` | length | Rayleigh range | Same as `GouyPhaseLaguerreGauss`. |
| `z` | `Measured[T]` | length | distance from the waist | Same as `GouyPhaseLaguerreGauss`. |
| `p` | integer | none | exact integer order | Not measured. |
| `l` | integer | none | exact integer order | Not measured. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GouyPhaseLaguerreGauss`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GouyPhaseLaguerreGauss` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GouyPhaseLaguerreGaussU(paraxial.Measured[float64]{Value: 2.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0}, 1, -2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
3.21751 0.12
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GouyPhaseLaguerreGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func GouyPhaseLaguerreGaussPropagate[T Float](values, stdDevs []T, corr [][]T, p uint32, l int32) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `GouyPhaseLaguerreGauss` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |
| `p` | integer | none | exact integer order | Not measured. |
| `l` | integer | none | exact integer order | Not measured. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GouyPhaseLaguerreGauss`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GouyPhaseLaguerreGauss` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GouyPhaseLaguerreGaussPropagate([]float64{2.0, 1.5}, []float64{0.1, 0.0}, nil, 1, -2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
3.21751 0.12
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `WaistFromBeamU`

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation. Use it when the inputs are measured.

**Call:** `func WaistFromBeamU[T Float](beamRadius, curvature, wavelength, index Measured[T]) (WaistResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beamRadius` | `Measured[T]` | length | beam radius | Same as `WaistFromBeam`. |
| `curvature` | `Measured[T]` | 1/length | wave front curvature | Same as `WaistFromBeam`. |
| `wavelength` | `Measured[T]` | length | vacuum wavelength | Same as `WaistFromBeam`. |
| `index` | `Measured[T]` | none | refractive index | Same as `WaistFromBeam`. |

**Result:** `WaistResult[T]` (fields `Radius` and `Position`), then an `error`. The value is the result of `WaistFromBeam`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `WaistFromBeam` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.WaistFromBeamU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g %.6g %.6g\n", r.Radius.Value, r.Radius.StdDev, r.Position.Value, r.Position.StdDev)
```

```text
0.000560816 2.08046e-06 -1.37097 0.0172476
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `WaistFromBeamPropagate`

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func WaistFromBeamPropagate[T Float](values, stdDevs []T, corr [][]T) (WaistResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `WaistFromBeam` | the nominal inputs, in plain-call order | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `WaistResult[T]` (fields `Radius` and `Position`), then an `error`. The value is the result of `WaistFromBeam`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `WaistFromBeam` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.WaistFromBeamPropagate([]float64{0.001, 0.5, 1.064e-06, 1.0}, []float64{1e-05, 0.0, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g %.6g %.6g\n", r.Radius.Value, r.Radius.StdDev, r.Position.Value, r.Position.StdDev)
```

```text
0.000560816 2.08046e-06 -1.37097 0.0172476
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `TransformQ`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:** `func TransformQ[T Float](m RayMatrix[T], q Complex[T]) (Complex[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix | All elements are finite. |
| `q` | `Complex[T]` | length | the q parameter of the beam before the system, a complex number with finite parts | Both parts finite; `Im` above 0. |

**Result:** Type: `Complex[T]`, then an `error`. The q parameter after the system. The `Complex[T]` is a struct. `Re` and `Im` are the real and imaginary parts, both in length units.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any matrix element or q component is not finite, or `q.Im` is at most 0. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when `C*q+D` is 0 or a result is not finite. Use a matrix with a nonzero denominator and a finite output.

**Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.2, 0.0, 1.0)
q, err := paraxial.TransformQ(m, paraxial.NewComplex(0.0, 1.0))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", q)
```

```text
{0.2 1}
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### `WaistAfterSystem`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:** `func WaistAfterSystem[T Float](m RayMatrix[T], waist Waist[T], wavelength, indexIn, indexOut T) (Waist[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix | All elements are finite. |
| `waist` | `Waist[T]` | length | the waist before the system: its radius and its position | Finite fields; radius above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | vacuum wavelength | Finite and above 0. |
| `indexIn` | `T` (`float32` or `float64`) | none | index before the system | Finite and above 0. |
| `indexOut` | `T` (`float32` or `float64`) | none | index after the system | Finite and above 0. |

**Result:** Type: `Waist[T]`, then an `error`. The new waist: its radius and its position. The `Waist[T]` is a struct. `Radius` is the beam radius at the waist, a length. `Position` is the signed distance from the output reference plane to the waist. A negative value puts the waist before that plane.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any matrix element or waist field is not finite, `waist.Radius` is at most 0, or a wavelength or index is not finite or is at most 0. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when the q denominator is 0, the output q has no positive imaginary part, or a result is not finite. Use a physical system with a finite positive beam size.

**Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.2, -5.0, 0.0)
w, err := paraxial.WaistAfterSystem(m, paraxial.NewWaist(0.001, 0.0), 1.064e-6, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
```

```text
{6.77363e-05 0.2}
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### `ModeOverlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Call:** `func ModeOverlap[T Float](q1, q2 Complex[T]) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q1` | `Complex[T]` | length | the q parameter of the first beam | Both parts finite; `Im` above 0. |
| `q2` | `Complex[T]` | length | the q parameter of the second beam | Both parts finite; `Im` above 0. Use the same medium, wavelength and length unit for both beams. |

**Result:** Type: `T`, then an `error`. A fraction of beam power from 0 to 1, with no unit. A value of 1 means a perfect fit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when either q value has a nonfinite part or an imaginary part at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
o, err := paraxial.ModeOverlap(paraxial.NewComplex(0.0, 0.3), paraxial.NewComplex(0.05, 0.4))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", o)
```

```text
0.974619
```

**Method:** The overlap integral of two Gaussian beams in closed form.

### `ModeMatchingDistances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Call:** `func ModeMatchingDistances[T Float](waistIn, waistOut, focalLength, wavelength, index T) (d1, d2 T, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistIn` | `T` (`float32` or `float64`) | length | radius of the first waist | Finite and above 0. |
| `waistOut` | `T` (`float32` or `float64`) | length | radius of the wanted waist | Finite and above 0. |
| `focalLength` | `T` (`float32` or `float64`) | length | focal length of the lens | Finite and above 0. |
| `wavelength` | `T` (`float32` or `float64`) | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` (`float32` or `float64`) | none | refractive index | Finite and above 0. |

**Result:** Type: 2 values of type `T`, then an `error`. Two distances in length units: `d1` from the first waist to the lens, and `d2` from the lens to the new waist. This is the solution with the plus sign in both distances. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any input is not finite or is at most 0. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when `focalLength` is below `pi*index*waistIn*waistOut/wavelength`, or an intermediate value or result is not finite. Increase the focal length to the threshold or reduce the waist radii.

**Example:**

```go
d1, d2, err := paraxial.ModeMatchingDistances(0.0005, 0.001, 2.0, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", d1, d2)
```

```text
2.67463 4.69852
```

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

### `GParameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:** `func GParameter[T Float](length, curvature T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` (`float32` or `float64`) | length | distance between the mirrors | Finite and above 0. |
| `curvature` | `T` (`float32` or `float64`) | 1 / length | mirror curvature | Finite. |

**Result:** Type: `T`, then an `error`. The g parameter `1-length*curvature`, with no unit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `length` is not finite or is at most 0, or `curvature` is not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
g, err := paraxial.GParameter(0.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
0.5
```

**Method:** One minus the length times the curvature.

### `CavityWaist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:** `func CavityWaist[T Float](length, curvature1, curvature2, wavelength T) (Waist[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` (`float32` or `float64`) | length | distance between the mirrors | Finite and above 0. |
| `curvature1` | `T` (`float32` or `float64`) | 1 / length | curvature of the first mirror | Finite. |
| `curvature2` | `T` (`float32` or `float64`) | 1 / length | curvature of the second mirror | Finite. |
| `wavelength` | `T` (`float32` or `float64`) | length | wavelength in the cavity | Finite and above 0. |

**Result:** Type: `Waist[T]`, then an `error`. A waist: its radius and its distance from the first mirror. The `Waist[T]` is a struct. `Radius` is the beam radius at the waist, a length. `Position` is the distance from the first mirror towards the second mirror.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `length` or `wavelength` is not finite or is at most 0, or either curvature is not finite. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when the cavity is unstable or a result is not finite. Choose `0 < g1*g2 < 1`, where `gi = 1-length*curvaturei`. The symmetric confocal case `g1 = g2 = 0` is also accepted.

**Example:**

```go
w, err := paraxial.CavityWaist(0.5, 1.0, 1.0, 1.064e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
```

```text
{0.000382954 0.25}
```

**Method:** The waist comes from the g numbers of the two mirrors.

### `MirrorSpotRadii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:** `func MirrorSpotRadii[T Float](length, curvature1, curvature2, wavelength T) (x, y T, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` (`float32` or `float64`) | length | distance between the mirrors | Finite and above 0. |
| `curvature1` | `T` (`float32` or `float64`) | 1 / length | curvature of the first mirror | Finite. |
| `curvature2` | `T` (`float32` or `float64`) | 1 / length | curvature of the second mirror | Finite. |
| `wavelength` | `T` (`float32` or `float64`) | length | wavelength in the cavity | Finite and above 0. |

**Result:** Type: 2 values of type `T`, then an `error`. Two radii in length units: `x` on the first mirror and `y` on the second mirror. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `length` or `wavelength` is not finite or is at most 0, or either curvature is not finite. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when the cavity is unstable or a result is not finite. Choose `0 < g1*g2 < 1`, where `gi = 1-length*curvaturei`. The symmetric confocal case `g1 = g2 = 0` is also accepted.

**Example:**

```go
x, y, err := paraxial.MirrorSpotRadii(0.5, 1.0, 1.0, 1.064e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", x, y)
```

```text
0.000442197 0.000442197
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### `GouyPhaseOnePass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:** `func GouyPhaseOnePass[T Float](length, curvature1, curvature2 T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` (`float32` or `float64`) | length | distance between the mirrors | Finite and above 0. |
| `curvature1` | `T` (`float32` or `float64`) | 1 / length | curvature of the first mirror | Finite. |
| `curvature2` | `T` (`float32` or `float64`) | 1 / length | curvature of the second mirror | Finite. |

**Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `length` is not finite or is at most 0, or either curvature is not finite. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when the cavity is unstable or a result is not finite. Choose `0 < g1*g2 < 1`, where `gi = 1-length*curvaturei`. The symmetric confocal case `g1 = g2 = 0` is also accepted.

**Example:**

```go
g, err := paraxial.GouyPhaseOnePass(0.5, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
1.0472
```

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

### `RoundTripStability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Call:** `func RoundTripStability[T Float](m RayMatrix[T]) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of one full round trip | Finite elements; determinant 1; `B` not 0; absolute value of `(A+D)/2` below 1. The determinant is a caller requirement; it is not checked. |

**Result:** Type: `T`, then an `error`. The half trace `(A+D)/2`, with no unit. A stable mode has an absolute value below 1 and `B` not 0. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any matrix element is not finite. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when the absolute half trace is at least 1 or `B` is 0. Use a stable round-trip matrix with nonzero `B`.

**Example:**

```go
m := paraxial.NewRayMatrix(0.5, 1.0, -0.75, 0.5)
s, err := paraxial.RoundTripStability(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
0.5
```

**Method:** Half of the sum of A and D of the round trip matrix.

### `RoundTripQ`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Call:** `func RoundTripQ[T Float](m RayMatrix[T]) (Complex[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of one full round trip | Finite elements; determinant 1; `B` not 0; absolute value of `(A+D)/2` below 1. The determinant is a caller requirement; it is not checked. |

**Result:** Type: `Complex[T]`, then an `error`. The q parameter of the repeating beam, a complex number. The `Complex[T]` is a struct. `Re` and `Im` are the real and imaginary parts, both in length units.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any matrix element is not finite. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when the absolute half trace is at least 1, `B` is 0, a result is not finite, or the positive imaginary part cannot be represented. Use a stable matrix and a length unit that keeps the mode representable.

**Example:**

```go
m := paraxial.NewRayMatrix(0.5, 1.0, -0.75, 0.5)
q, err := paraxial.RoundTripQ(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", q)
```

```text
{0 1.1547}
```

**Method:** The q law is set equal to q, and the result is solved for q.

### `RoundTripGouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Call:** `func RoundTripGouy[T Float](m RayMatrix[T]) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of one full round trip | Finite elements; determinant 1; `B` not 0; absolute value of `(A+D)/2` below 1. The determinant is a caller requirement; it is not checked. |

**Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any matrix element is not finite. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when the absolute half trace is at least 1 or `B` is 0. Use a stable round-trip matrix with nonzero `B`.

**Example:**

```go
m := paraxial.NewRayMatrix(0.5, 1.0, -0.75, 0.5)
g, err := paraxial.RoundTripGouy(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
1.0472
```

**Method:** The arc cosine of half of the sum of A and D.

### `ThickLensMatrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:** `func ThickLensMatrix[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex T) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature1` | `T` (`float32` or `float64`) | 1 / length | curvature of the first face | Finite. |
| `curvature2` | `T` (`float32` or `float64`) | 1 / length | curvature of the second face | Finite. |
| `thickness` | `T` (`float32` or `float64`) | length | thickness on the axis | Finite and at least 0. |
| `lensIndex` | `T` (`float32` or `float64`) | none | index of the glass | Finite and above 0. |
| `mediumIndex` | `T` (`float32` or `float64`) | none | index around the lens | Finite and above 0. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when either curvature is not finite, `thickness` is not finite or is negative, or either index is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
m, err := paraxial.ThickLensMatrix(10.0, -10.0, 0.01, 1.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{0.966667 0.00666667 -9.83333 0.966667}
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### `ThickLensFocalLength`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:** `func ThickLensFocalLength[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature1` | `T` (`float32` or `float64`) | 1 / length | curvature of the first face | Finite. |
| `curvature2` | `T` (`float32` or `float64`) | 1 / length | curvature of the second face | Finite. |
| `thickness` | `T` (`float32` or `float64`) | length | thickness on the axis | Finite and at least 0. |
| `lensIndex` | `T` (`float32` or `float64`) | none | index of the glass | Finite and above 0. |
| `mediumIndex` | `T` (`float32` or `float64`) | none | index around the lens | Finite and above 0. |

**Result:** Type: `T`, then an `error`. The focal length, in your length unit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when either curvature is not finite, `thickness` is not finite or is negative, or either index is not finite or is at most 0. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when the lens power is 0 or the focal length is not finite. Use a lens with nonzero power and a representable focal length.

**Example:**

```go
f, err := paraxial.ThickLensFocalLength(10.0, -10.0, 0.01, 1.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", f)
```

```text
0.101695
```

**Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### `ThinLensImage`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:** `func ThinLensImage[T Float](focalLength, objectDistance T) (Image[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` (`float32` or `float64`) | length | focal length | Finite and not 0. |
| `objectDistance` | `T` (`float32` or `float64`) | length | distance from the object to the lens | Finite. |

**Result:** Type: `Image[T]`, then an `error`. An image: its distance behind the lens and its magnification. The `Image[T]` is a struct. `Distance` is the distance from the system to the image, a length. `Magnification` is the signed image height divided by the object height, with no unit. A negative value means an inverted image. A negative `Distance` means a virtual image.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when either input is not finite, or `focalLength` is 0. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when `objectDistance` equals `focalLength` or a result is not finite. Move the object away from the focal plane.

**Example:**

```go
img, err := paraxial.ThinLensImage(0.1, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", img)
```

```text
{0.2 -1}
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### `AbbeNumber`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:** `func AbbeNumber[T Float](indexD, indexF, indexC T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `indexD` | `T` (`float32` or `float64`) | none | index at the yellow d line | Finite and above 0. |
| `indexF` | `T` (`float32` or `float64`) | none | index at the blue F line | Finite and above 0. |
| `indexC` | `T` (`float32` or `float64`) | none | index at the red C line | Finite and above 0, and not equal to `indexF`. |

**Result:** Type: `T`, then an `error`. The Abbe number. A high number means little colour spread. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any index is not finite or is at most 0, or `indexF-indexC` is 0 or not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
v, err := paraxial.AbbeNumber(1.5168, 1.5224, 1.5143)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", v)
```

```text
63.8025
```

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### `PartialDispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:** `func PartialDispersion[T Float](indexShort, indexLong, indexF, indexC T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `indexShort` | `T` (`float32` or `float64`) | none | index at the shorter wavelength | Finite and above 0. |
| `indexLong` | `T` (`float32` or `float64`) | none | index at the longer wavelength | Finite and above 0. |
| `indexF` | `T` (`float32` or `float64`) | none | index at the F line | Finite and above 0. |
| `indexC` | `T` (`float32` or `float64`) | none | index at the C line | Finite and above 0, and not equal to `indexF`. |

**Result:** Type: `T`, then an `error`. The partial dispersion, a number without a unit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any index is not finite or is at most 0, or `indexF-indexC` is 0 or not finite. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
p, err := paraxial.PartialDispersion(1.5228, 1.5168, 1.5224, 1.5143)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", p)
```

```text
0.740741
```

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### `AxialColour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:** `func AxialColour[T Float](focalLength, abbe T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` (`float32` or `float64`) | length | focal length | Finite and not 0. |
| `abbe` | `T` (`float32` or `float64`) | none | Abbe number of the glass | Finite and not 0. |

**Result:** Type: `T`, then an `error`. The focus shift, in your length unit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when either input is not finite or is 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
s, err := paraxial.AxialColour(0.1, 64.17)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
0.00155836
```

**Method:** The focal length divided by the Abbe number.

### `AchromatPowers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Call:** `func AchromatPowers[T Float](power, abbe1, abbe2 T) (p1, p2 T, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `T` (`float32` or `float64`) | 1 / length | the wanted power of the pair | Finite and not 0. |
| `abbe1` | `T` (`float32` or `float64`) | none | Abbe number of the first glass | Finite and not 0. |
| `abbe2` | `T` (`float32` or `float64`) | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe1`. |

**Result:** Type: 2 values of type `T`, then an `error`. Two powers in 1 per length: `p1` for the first lens and `p2` for the second lens. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any input is not finite or is 0, or the two Abbe numbers are equal. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
p1, p2, err := paraxial.AchromatPowers(10.0, 64.17, 36.37)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", p1, p2)
```

```text
23.0827 -13.0827
```

**Method:** The two powers add up to the total power, and their colour effects cancel.

### `SecondarySpectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:** `func SecondarySpectrum[T Float](focalLength, partial1, abbe1, partial2, abbe2 T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` (`float32` or `float64`) | length | focal length of the pair | Finite and not 0. |
| `partial1` | `T` (`float32` or `float64`) | none | partial dispersion of the first glass | Finite. |
| `abbe1` | `T` (`float32` or `float64`) | none | Abbe number of the first glass | Finite and not 0. |
| `partial2` | `T` (`float32` or `float64`) | none | partial dispersion of the second glass | Finite. |
| `abbe2` | `T` (`float32` or `float64`) | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe1`. |

**Result:** Type: `T`, then an `error`. The focus shift that stays, in your length unit. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any input is not finite, `focalLength` or either Abbe number is 0, or the two Abbe numbers are equal. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
s, err := paraxial.SecondarySpectrum(0.1, 0.5349, 64.17, 0.5600, 36.37)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
-9.02878e-05
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### `NewCardinalPoints`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:** `func NewCardinalPoints[T Float](m RayMatrix[T], indexIn, indexOut T) (CardinalPoints[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix | All elements are finite. |
| `indexIn` | `T` (`float32` or `float64`) | none | index in front of the system | Finite and above 0. |
| `indexOut` | `T` (`float32` or `float64`) | none | index behind the system | Finite and above 0. |

**Result:** Type: `CardinalPoints[T]`, then an `error`. The power and the places of the focal, principal and nodal points. The `CardinalPoints[T]` is a struct. `Power` is the optical power, 1 per length. `FrontFocalPoint`, `BackFocalPoint`, `FrontPrincipalPoint`, `BackPrincipalPoint`, `FrontNodalPoint` and `BackNodalPoint` are signed places on the axis, each a length. Front points refer to the input plane. Back points refer to the output plane. Positive coordinates follow the light.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any matrix element is not finite, or either index is not finite or is at most 0. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when `m.C` is 0 or a result is not finite. Use a system with nonzero power.

**Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.01, -10.0, 0.9)
c, err := paraxial.NewCardinalPoints(m, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", c)
```

```text
{10 -0.09 0.1 0.01 -0 0.01 -0}
```

**Method:** The points are read from the elements of the matrix and the two indices.

### `SystemImage`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Call:** `func SystemImage[T Float](m RayMatrix[T], objectDistance T) (Image[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix, from its input plane to its output plane | All elements are finite. |
| `objectDistance` | `T` (`float32` or `float64`) | length | distance from the front of the system to the object | Finite. |

**Result:** Type: `Image[T]`, then an `error`. An image: its distance and its magnification. The `Image[T]` is a struct. `Distance` is the distance from the system to the image, a length. `Magnification` is the signed image height divided by the object height, with no unit. A negative value means an inverted image. A negative `Distance` means a virtual image.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any matrix element or `objectDistance` is not finite. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when `m.C*objectDistance+m.D` is 0 or a result is not finite. Move the object away from the position that sends the image to infinity.

**Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.01, -10.0, 0.9)
img, err := paraxial.SystemImage(m, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", img)
```

```text
{0.190909 -0.909091}
```

**Method:** The image is where the ray height after the system is 0 for any start slope.

### `MatrixFromCardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Call:** `func MatrixFromCardinal[T Float](power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut T) (RayMatrix[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `T` (`float32` or `float64`) | 1 / length | the power of the system | Finite and not 0. |
| `frontPrincipalPoint` | `T` (`float32` or `float64`) | length | place of the front principal point | Finite. |
| `backPrincipalPoint` | `T` (`float32` or `float64`) | length | place of the back principal point | Finite. |
| `indexIn` | `T` (`float32` or `float64`) | none | index in front | Finite and above 0. |
| `indexOut` | `T` (`float32` or `float64`) | none | index behind | Finite and above 0. |

**Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when the power or a principal point is not finite, or either index is not finite or is at most 0. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when `power` is 0 or a result is not finite. Use a nonzero power that gives finite elements.

**Example:**

```go
m, err := paraxial.MatrixFromCardinal(10.0, 0.003, -0.003, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{0.97 0.00591 -10 0.97}
```

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### `SurfaceSeidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:** `func SurfaceSeidel[T Float](curvature, indexBefore, indexAfter T, marginal, chief Ray[T]) (SeidelSums[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` (`float32` or `float64`) | 1 / length | curvature of the surface | Finite. |
| `indexBefore` | `T` (`float32` or `float64`) | none | index before the surface | Finite and above 0. |
| `indexAfter` | `T` (`float32` or `float64`) | none | index after the surface | Finite and above 0. |
| `marginal` | `Ray[T]` | height: length; slope: radians | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope | Finite. |
| `chief` | `Ray[T]` | height: length; slope: radians | the chief ray (a ray through the centre of the opening), as height and slope | Finite. |

**Result:** Type: `SeidelSums[T]`, then an `error`. The five Seidel sums for the surface. The `SeidelSums[T]` is a struct. `Spherical`, `Coma`, `Astigmatism`, `Petzval` and `Distortion` are the five Seidel sums, each a length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when a curvature or ray field is not finite, or either index is not finite or is at most 0. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
s, err := paraxial.SurfaceSeidel(10.0, 1.0, 1.5, paraxial.NewRay(0.01, 0.0), paraxial.NewRay(0.0, 0.1))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
{2.22222e-06 2.22222e-06 2.22222e-06 3.33333e-06 5.55556e-06}
```

**Method:** The third-order formulas of Seidel for a spherical surface.

### `SystemSeidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Call:** `func SystemSeidel[T Float](curvatures, indices, gaps []T, marginal, chief Ray[T]) (SeidelSums[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvatures` | `[]T` | 1 / length | a list with the curvature of each surface | Finite. |
| `indices` | `[]T` | none | a list with the index before the first surface and the index after each surface. It has one more element than `curvatures` | Finite and above 0. |
| `gaps` | `[]T` | length | a list with the distance from each surface to the next one. It has `max(len(curvatures)-1, 0)` elements | Finite. |
| `marginal` | `Ray[T]` | height: length; slope: radians | the marginal ray at the first surface | Finite fields. |
| `chief` | `Ray[T]` | height: length; slope: radians | the chief ray at the first surface | Finite fields. |

**Result:** Type: `SeidelSums[T]`, then an `error`. The five Seidel sums for the whole system. The `SeidelSums[T]` is a struct. `Spherical`, `Coma`, `Astigmatism`, `Petzval` and `Distortion` are the five Seidel sums, each a length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when a curvature, gap, or ray field is not finite, an index is not finite or is at most 0, or a slice has the wrong length. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
marginal := paraxial.NewRay(0.01, 0.0)
chief := paraxial.NewRay(0.0, 0.1)
s, err := paraxial.SystemSeidel([]float64{10.0, -5.0}, []float64{1.0, 1.5, 1.0}, []float64{0.01}, marginal, chief)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
{9.7573e-06 -3.62131e-06 6.75394e-06 5e-06 7.48644e-07}
```

**Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

### `StopShiftSeidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:** `func StopShiftSeidel[T Float](sums SeidelSums[T], e T) (SeidelSums[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | `SeidelSums[T]` | length | the five Seidel sums for the first stop place | Finite. |
| `e` | `T` (`float32` or `float64`) | none | the stop shift, a number without a unit | Finite. |

**Result:** Type: `SeidelSums[T]`, then an `error`. The five Seidel sums for the new stop place. The `SeidelSums[T]` is a struct. `Spherical`, `Coma`, `Astigmatism`, `Petzval` and `Distortion` are the five Seidel sums, each a length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when `e` is not finite and all input sums are finite. Correct the named input to meet the limits above.
`ErrNoValue` (`*paraxial.NoValueError`) when any input sum or output sum is not finite. Supply finite sums and reduce the shift if the output overflows.

**Example:**

```go
sums := paraxial.SeidelSums[float64]{Spherical: 0.1, Coma: 0.02, Astigmatism: 0.01, Petzval: 0.005, Distortion: 0.0}
s, err := paraxial.StopShiftSeidel(sums, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
{0.1 0.07 0.055 0.005 0.045}
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### `ThinLensSeidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:** `func ThinLensSeidel[T Float](power, lensIndex, shape, position, height, lagrange T) (SeidelSums[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `T` (`float32` or `float64`) | 1 / length | power of the lens | Finite and not 0. |
| `lensIndex` | `T` (`float32` or `float64`) | none | index of the glass | Finite and above 1. |
| `shape` | `T` (`float32` or `float64`) | none | the shape factor of the lens | Finite. |
| `position` | `T` (`float32` or `float64`) | none | the object position factor | Finite. |
| `height` | `T` (`float32` or `float64`) | length | marginal ray height at the lens | Finite. |
| `lagrange` | `T` (`float32` or `float64`) | length | the Lagrange invariant of the system | Finite. |

**Result:** Type: `SeidelSums[T]`, then an `error`. The five Seidel sums for the lens. The `SeidelSums[T]` is a struct. `Spherical`, `Coma`, `Astigmatism`, `Petzval` and `Distortion` are the five Seidel sums, each a length.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when any input is not finite, `power` is 0, or `lensIndex` is at most 1. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
s, err := paraxial.ThinLensSeidel(10.0, 1.5, 0.0, 0.0, 0.01, 0.001)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
{2.25e-05 0 1e-05 6.66667e-06 0}
```

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### `BestFormShape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:** `func BestFormShape[T Float](lensIndex, position T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lensIndex` | `T` (`float32` or `float64`) | none | index of the glass | Finite and above 1. |
| `position` | `T` (`float32` or `float64`) | none | the object position factor | Finite. |

**Result:** Type: `T`, then an `error`. The shape factor of the best lens. The type `T` is the float type of the call.

**Errors:** `ErrInvalidInput` (`*paraxial.InvalidInputError`) when either input is not finite, or `lensIndex` is at most 1. Correct the named input to meet the limits above. `ErrNoValue` (`*paraxial.NoValueError`) when an intermediate value or result is not finite. Use less extreme inputs or use `float64`.

**Example:**

```go
x, err := paraxial.BestFormShape(1.5, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", x)
```

```text
-0
```

**Method:** The shape that sets the spherical sum to its smallest value.

### `NewRayMatrix`

**In plain words:** Makes a ray matrix from its four elements. Use it when you already know the matrix.

**Call:** `func NewRayMatrix[T Float](a, b, c, d T) RayMatrix[T]`

This constructor does not check its inputs.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a, d` | `T` (`float32` or `float64`) | none | diagonal elements | No check here; use finite values for computing functions. |
| `b` | `T` (`float32` or `float64`) | length | height per slope | No check here; use finite values for computing functions. |
| `c` | `T` (`float32` or `float64`) | 1 / length | slope per height | No check here; use finite values for computing functions. |

**Result:** A `RayMatrix[T]` with fields `A`, `B`, `C`, `D`, in that order. `A` and `D` have no unit. `B` has length units. `C` has inverse length units.

**Errors:** None. No error value is returned. Computing functions check the fields later.

**Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.1, 0.0, 1.0)
fmt.Printf("%.6g\n", m)
```

```text
{1 0.1 0 1}
```

**Method:** The constructor sets the struct fields directly.

### `RayMatrixIdentity`

**In plain words:** Makes a matrix that leaves a ray unchanged. Use it as the start of a system.

**Call:** `func RayMatrixIdentity[T Float]() RayMatrix[T]`

This constructor does not check its inputs.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| None | — | — | No value arguments. Specify `T`, for example `[float64]`. | — |

**Result:** A `RayMatrix[T]` with fields `A=1`, `B=0`, `C=0`, `D=1`. `A` and `D` have no unit. `B` has length units. `C` has inverse length units.

**Errors:** None. No error value is returned. Computing functions check the fields later.

**Example:**

```go
m := paraxial.RayMatrixIdentity[float64]()
fmt.Printf("%.6g\n", m)
```

```text
{1 0 0 1}
```

**Method:** The constructor sets the struct fields directly.

### `NewRay`

**In plain words:** Makes a ray from its height and slope. Use it to set the ray at a reference plane.

**Call:** `func NewRay[T Float](height, slope T) Ray[T]`

This constructor does not check its inputs.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `height` | `T` (`float32` or `float64`) | length | height above the axis | No check here; use finite values for computing functions. |
| `slope` | `T` (`float32` or `float64`) | none | tangent of the ray angle; the small angle in radians for paraxial use | No check here; use finite values for computing functions. |

**Result:** A `Ray[T]` with fields `Height` and `Slope`, in that order. `Height` has length units. `Slope` has no unit.

**Errors:** None. No error value is returned. Computing functions check the fields later.

**Example:**

```go
r := paraxial.NewRay(0.002, 0.01)
fmt.Printf("%.6g\n", r)
```

```text
{0.002 0.01}
```

**Method:** The constructor sets the struct fields directly.

### `NewComplex`

**In plain words:** Makes a complex number from its real and imaginary parts. Use it to set a beam q parameter.

**Call:** `func NewComplex[T Float](re, im T) Complex[T]`

This constructor does not check its inputs.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` (`float32` or `float64`) | length for q | real part | No check here; use finite values for computing functions. |
| `im` | `T` (`float32` or `float64`) | length for q | imaginary part | No check here; use finite values for computing functions. |

**Result:** A `Complex[T]` with fields `Re` and `Im`, in that order. Both have length units when used as a q parameter.

**Errors:** None. No error value is returned. Computing functions check the fields later.

**Example:**

```go
q := paraxial.NewComplex(0.1, 0.5)
fmt.Printf("%.6g\n", q)
```

```text
{0.1 0.5}
```

**Method:** The constructor sets the struct fields directly.

### `NewWaist`

**In plain words:** Makes a beam waist from its radius and position. Use it to set the input beam for a system.

**Call:** `func NewWaist[T Float](radius, position T) Waist[T]`

This constructor does not check its inputs.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `T` (`float32` or `float64`) | length | beam radius at its narrowest plane | No check here; use finite values for computing functions. |
| `position` | `T` (`float32` or `float64`) | length | signed distance from the reference plane to the waist; negative is before it | No check here; use finite values for computing functions. |

**Result:** A `Waist[T]` with fields `Radius` and `Position`, in that order. Both have length units.

**Errors:** None. No error value is returned. Computing functions check the fields later.

**Example:**

```go
w := paraxial.NewWaist(0.001, -0.2)
fmt.Printf("%.6g\n", w)
```

```text
{0.001 -0.2}
```

**Method:** The constructor sets the struct fields directly.

### `NewMeasured`

**In plain words:** Makes a measured number: a value with its standard deviation.

**Call:** `func NewMeasured[T Float](value, stdDev T) (Measured[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `T` (`float32` or `float64`) | any | the measured value | Any number. |
| `stdDev` | `T` (`float32` or `float64`) | same as value | the standard deviation | Finite and at least 0. |

**Result:** Type: `Measured[T]`, then an `error`. The value and its standard deviation.

**Errors:** `*paraxial.BadStdDevError` when `stdDev` is negative, infinite or NaN. Read it with `errors.As`.

**Example:**

```go
m, err := paraxial.NewMeasured(1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Println(m.Value, m.StdDev)
```

```text
1 0.1
```

**Method:** The function checks the standard deviation and stores both numbers.

### `Exact`

**In plain words:** Makes a measured number that has no uncertainty.

**Call:** `func Exact[T Float](value T) Measured[T]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `T` (`float32` or `float64`) | any | the exact value | Any number. |

**Result:** Type: `Measured[T]`. The value with a standard deviation of 0.

**Errors:** None. No error value is returned.

**Example:**

```go
m := paraxial.Exact(2.0)
fmt.Println(m.Value, m.StdDev)
```

```text
2 0
```

**Method:** The function sets the standard deviation to 0.

### `Propagate`

**In plain words:** Gives the standard deviation of a result from its gradient and the uncertainty of each input.

**Call:** `func Propagate[T Float](value T, gradient []T, inputs []Input[T], corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `T` (`float32` or `float64`) | of the result | the result for the nominal inputs | Any number. |
| `gradient` | `[]T` | per input | the partial derivative of the result for each input, in order | One finite number for each input. |
| `inputs` | `[]Input[T]` | see each field | name, measured value and range of each input | Standard deviations finite and at least 0; a positive input must be above 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no correlation | Symmetric, diagonal 1, positive semidefinite. |

**Result:** Type: `Result[T]`, then an `error`. The value, the standard deviation, the full gradient and a `Warning` that is `near_limit` when two standard deviations of an input leave its range.

**Errors:** `*paraxial.BadStdDevError` for a bad standard deviation, `*paraxial.BadCorrelationError` for a bad matrix, `ErrInvalidInput` (`*paraxial.InvalidInputError`) for a bad nominal value or a wrong gradient length, and `*paraxial.UnavailableError` when a needed derivative is not finite. Read them with `errors.As`.

**Example:**

```go
in := []paraxial.Input[float64]{
	{Name: "a", Measured: paraxial.Measured[float64]{Value: 5, StdDev: 0.5}},
	{Name: "b", Measured: paraxial.Exact(6.0)},
}
r, err := paraxial.Propagate(1.0, []float64{2, -3}, in, nil)
if err != nil {
	panic(err)
}
fmt.Println(r)
```

```text
1 +/- 1
```

**Method:** The variance is the double sum of gradient, standard deviation and correlation products; an exact input adds nothing.

### `PropagateSeams`

**In plain words:** Does the same for results that change form at a seam, and takes all sides of a seam that is near.

**Call:** `func PropagateSeams[T Float](inputs []Input[T], corr [][]T, seams []Seam[T], outputs []SeamOutput[T]) ([]Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | `[]Input[T]` | see each field | name, measured value and range of each input | As for `Propagate`. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` | As for `Propagate`. |
| `seams` | `[]Seam[T]` | see each field | each seam: the deciding quantity, its standard deviation and the runtime step | Finite numbers. |
| `outputs` | `[]SeamOutput[T]` | see each field | the value and gradient of each output on each side combination | `1<<n` branches for `n` seams. |

**Result:** Type: `[]Result[T]`, then an `error`. An output near a seam has the standard deviation u + s and a `near_limit` warning. An output whose step s is above 0.01 u has a NaN value and an `Err`.

**Errors:** The errors of `Propagate`, and `*paraxial.UnavailableError` when no output is available. Read them with `errors.As`.

**Example:**

```go
seams := []paraxial.Seam[float64]{{Name: "s", Decider: 1, StdDev: 1, Step: 0.005}}
in := []paraxial.Input[float64]{{Name: "a", Measured: paraxial.Measured[float64]{Value: 1, StdDev: 1}}}
o := paraxial.SeamOutput[float64]{Seams: []int{0}, Branches: []paraxial.Branch[float64]{
	{Value: 1, Gradient: []float64{1}}, {Value: 2, Gradient: []float64{2}},
}}
r, err := paraxial.PropagateSeams(in, nil, seams, []paraxial.SeamOutput[float64]{o})
if err != nil {
	panic(err)
}
fmt.Println(r[0])
```

```text
2 +/- 2.005 (warning: near_limit: s)
```

**Method:** The function takes the largest standard deviation of the side combinations and adds the step.

### `AbbeNumberU`

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation. Use it when the inputs are measured.

**Call:** `func AbbeNumberU[T Float](indexD, indexF, indexC Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `indexD` | `Measured[T]` | none | index at the d line | Same as `AbbeNumber`. |
| `indexF` | `Measured[T]` | none | index at the F line | Same as `AbbeNumber`. |
| `indexC` | `Measured[T]` | none | index at the C line | Same as `AbbeNumber`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `AbbeNumber`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `AbbeNumber` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.AbbeNumberU(paraxial.Measured[float64]{Value: 1.5168, StdDev: 0.0001}, paraxial.Measured[float64]{Value: 1.5224, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5143, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
63.8025 0.0123457
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `AbbeNumberPropagate`

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func AbbeNumberPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `AbbeNumber` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `AbbeNumber`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `AbbeNumber` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.AbbeNumberPropagate([]float64{1.5168, 1.5224, 1.5143}, []float64{0.0001, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
63.8025 0.0123457
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `AchromatPowersU`

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation. Use it when the inputs are measured.

**Call:** `func AchromatPowersU[T Float](power, abbe1, abbe2 Measured[T]) (AchromatResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `Measured[T]` | none | total power | Same as `AchromatPowers`. |
| `abbe1` | `Measured[T]` | none | Abbe number of lens 1 | Same as `AchromatPowers`. |
| `abbe2` | `Measured[T]` | none | Abbe number of lens 2 | Same as `AchromatPowers`. |

**Result:** `AchromatResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `AchromatPowers`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `AchromatPowers` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.AchromatPowersU(paraxial.Measured[float64]{Value: 10.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 64.0, StdDev: 0}, paraxial.Measured[float64]{Value: 36.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("Power1 %.6g %.6g\n", r.Power1.Value, r.Power1.StdDev)
fmt.Printf("Power2 %.6g %.6g\n", r.Power2.Value, r.Power2.StdDev)
```

```text
Power1 22.8571 0.228571
Power2 -12.8571 0.128571
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `AchromatPowersPropagate`

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func AchromatPowersPropagate[T Float](values, stdDevs []T, corr [][]T) (AchromatResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `AchromatPowers` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `AchromatResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `AchromatPowers`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `AchromatPowers` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.AchromatPowersPropagate([]float64{10.0, 64.0, 36.0}, []float64{0.1, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("Power1 %.6g %.6g\n", r.Power1.Value, r.Power1.StdDev)
fmt.Printf("Power2 %.6g %.6g\n", r.Power2.Value, r.Power2.StdDev)
```

```text
Power1 22.8571 0.228571
Power2 -12.8571 0.128571
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `AxialColourU`

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation. Use it when the inputs are measured.

**Call:** `func AxialColourU[T Float](focalLength, abbe Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `Measured[T]` | none | focal length | Same as `AxialColour`. |
| `abbe` | `Measured[T]` | none | Abbe number | Same as `AxialColour`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `AxialColour`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `AxialColour` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.AxialColourU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001}, paraxial.Measured[float64]{Value: 64.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.0015625 1.5625e-05
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `AxialColourPropagate`

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func AxialColourPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `AxialColour` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `AxialColour`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `AxialColour` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.AxialColourPropagate([]float64{0.1, 64.0}, []float64{0.001, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.0015625 1.5625e-05
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `BestFormShapeU`

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation. Use it when the inputs are measured.

**Call:** `func BestFormShapeU[T Float](lensIndex, position Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lensIndex` | `Measured[T]` | none | lens index | Same as `BestFormShape`. |
| `position` | `Measured[T]` | none | position factor | Same as `BestFormShape`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `BestFormShape`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `BestFormShape` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.BestFormShapeU(paraxial.Measured[float64]{Value: 1.5, StdDev: 0.01}, paraxial.Measured[float64]{Value: 0.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
-0 0
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `BestFormShapePropagate`

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func BestFormShapePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `BestFormShape` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `BestFormShape`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `BestFormShape` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.BestFormShapePropagate([]float64{1.5, 0.0}, []float64{0.01, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
-0 0
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `CavityWaistU`

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func CavityWaistU[T Float](length, curvature1, curvature2, wavelength Measured[T]) (CavityWaistResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `Measured[T]` | none | cavity length | Same as `CavityWaist`. |
| `curvature1` | `Measured[T]` | none | curvature of mirror 1 | Same as `CavityWaist`. |
| `curvature2` | `Measured[T]` | none | curvature of mirror 2 | Same as `CavityWaist`. |
| `wavelength` | `Measured[T]` | none | vacuum wavelength | Same as `CavityWaist`. |

**Result:** `CavityWaistResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `CavityWaist`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `CavityWaist` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.CavityWaistU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("Radius %.6g %.6g\n", r.Radius.Value, r.Radius.StdDev)
fmt.Printf("Position %.6g %.6g\n", r.Position.Value, r.Position.StdDev)
```

```text
Radius 0.000382954 1.27651e-07
Position 0.25 0.0005
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `CavityWaistPropagate`

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func CavityWaistPropagate[T Float](values, stdDevs []T, corr [][]T) (CavityWaistResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `CavityWaist` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `CavityWaistResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `CavityWaist`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `CavityWaist` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.CavityWaistPropagate([]float64{0.5, 1.0, 1.0, 1.064e-06}, []float64{0.001, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("Radius %.6g %.6g\n", r.Radius.Value, r.Radius.StdDev)
fmt.Printf("Position %.6g %.6g\n", r.Position.Value, r.Position.StdDev)
```

```text
Radius 0.000382954 1.27651e-07
Position 0.25 0.0005
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `CurvedInterfaceU`

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation. Use it when the inputs are measured.

**Call:** `func CurvedInterfaceU[T Float](curvature, indexBefore, indexAfter Measured[T]) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `Measured[T]` | none | surface curvature | Same as `CurvedInterface`. |
| `indexBefore` | `Measured[T]` | none | index before | Same as `CurvedInterface`. |
| `indexAfter` | `Measured[T]` | none | index after | Same as `CurvedInterface`. |

**Result:** `MatrixResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `CurvedInterface`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `CurvedInterface` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.CurvedInterfaceU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
```

```text
A 1 0
B 0 0
C -0.0333333 0.000333333
D 0.666667 0
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `CurvedInterfacePropagate`

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func CurvedInterfacePropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `CurvedInterface` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `MatrixResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `CurvedInterface`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `CurvedInterface` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.CurvedInterfacePropagate([]float64{0.1, 1.0, 1.5}, []float64{0.001, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
```

```text
A 1 0
B 0 0
C -0.0333333 0.000333333
D 0.666667 0
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `CurvedMirrorU`

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation. Use it when the inputs are measured.

**Call:** `func CurvedMirrorU[T Float](curvature Measured[T]) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `Measured[T]` | none | mirror curvature | Same as `CurvedMirror`. |

**Result:** `MatrixResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `CurvedMirror`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `CurvedMirror` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.CurvedMirrorU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
```

```text
A 1 0
B 0 0
C -1 0.02
D 1 0
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `CurvedMirrorPropagate`

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func CurvedMirrorPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `CurvedMirror` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `MatrixResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `CurvedMirror`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `CurvedMirror` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.CurvedMirrorPropagate([]float64{0.5}, []float64{0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
```

```text
A 1 0
B 0 0
C -1 0.02
D 1 0
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GParameterU`

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func GParameterU[T Float](length, curvature Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `Measured[T]` | none | cavity length | Same as `GParameter`. |
| `curvature` | `Measured[T]` | none | mirror curvature | Same as `GParameter`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GParameter`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GParameter` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GParameterU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.5 0.001
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GParameterPropagate`

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func GParameterPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `GParameter` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GParameter`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GParameter` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GParameterPropagate([]float64{0.5, 1.0}, []float64{0.001, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.5 0.001
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GouyPhaseOnePassU`

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func GouyPhaseOnePassU[T Float](length, curvature1, curvature2 Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `Measured[T]` | none | cavity length | Same as `GouyPhaseOnePass`. |
| `curvature1` | `Measured[T]` | none | curvature of mirror 1 | Same as `GouyPhaseOnePass`. |
| `curvature2` | `Measured[T]` | none | curvature of mirror 2 | Same as `GouyPhaseOnePass`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GouyPhaseOnePass`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GouyPhaseOnePass` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GouyPhaseOnePassU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
1.0472 0.0011547
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GouyPhaseOnePassPropagate`

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func GouyPhaseOnePassPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `GouyPhaseOnePass` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `GouyPhaseOnePass`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GouyPhaseOnePass` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GouyPhaseOnePassPropagate([]float64{0.5, 1.0, 1.0}, []float64{0.001, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
1.0472 0.0011547
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GrinMediumU`

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation. Use it when the inputs are measured.

**Call:** `func GrinMediumU[T Float](length, gradient Measured[T]) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `Measured[T]` | none | medium length | Same as `GrinMedium`. |
| `gradient` | `Measured[T]` | none | gradient constant | Same as `GrinMedium`. |

**Result:** `MatrixResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `GrinMedium`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GrinMedium` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GrinMediumU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001}, paraxial.Measured[float64]{Value: 10.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
```

```text
A 0.540302 0.00841471
B 0.0841471 0.000540302
C -8.41471 0.0540302
D 0.540302 0.00841471
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `GrinMediumPropagate`

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func GrinMediumPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `GrinMedium` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `MatrixResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `GrinMedium`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `GrinMedium` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.GrinMediumPropagate([]float64{0.1, 10.0}, []float64{0.001, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
```

```text
A 0.540302 0.00841471
B 0.0841471 0.000540302
C -8.41471 0.0540302
D 0.540302 0.00841471
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ComposeU`

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation. Use it when the inputs are measured.

**Call:** `func ComposeU[T Float](second, first MeasuredMatrix[T]) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | `MeasuredMatrix[T]` | none | the second ray matrix; each entry has a value and a standard deviation | Same as `Compose`. |
| `first` | `MeasuredMatrix[T]` | none | the first ray matrix; each entry has a value and a standard deviation | Same as `Compose`. |

**Result:** `MatrixResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `Compose`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `Compose` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ComposeU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}}, paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}})
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
```

```text
A 0.9 0.0141421
B 1.05 0.005
C -0.42 0.002
D 1.11 0
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ComposePropagate`

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func ComposePropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `Compose` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `MatrixResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `Compose`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `Compose` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ComposePropagate([]float64{1.0, 0.5, -0.2, 1.1, 1.0, 0.5, -0.2, 1.1}, []float64{0.01, 0, 0, 0, 0.01, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
```

```text
A 0.9 0.0141421
B 1.05 0.005
C -0.42 0.002
D 1.11 0
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `DeterminantU`

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation. Use it when the inputs are measured.

**Call:** `func DeterminantU[T Float](m MeasuredMatrix[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `MeasuredMatrix[T]` | none | the ray matrix (fields A, B, C, D); each entry has a value and a standard deviation | Same as `Determinant`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `Determinant`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `Determinant` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.DeterminantU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
1.2 0.011
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `DeterminantPropagate`

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func DeterminantPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `Determinant` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `Determinant`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `Determinant` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.DeterminantPropagate([]float64{1.0, 0.5, -0.2, 1.1}, []float64{0.01, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
1.2 0.011
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `PropagationU`

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation. Use it when the inputs are measured.

**Call:** `func PropagationU[T Float](distance Measured[T]) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `T` | length | the signed distance | Finite. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `Propagation`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `Propagation` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.PropagationU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.B.Value, r.B.StdDev)
```

```text
0.1 0.001
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `PropagationPropagate`

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func PropagationPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `Propagation` | the nominal inputs, in plain-call order (a matrix is a, b, c, d; a ray is height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `Propagation`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `Propagation` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.PropagationPropagate([]float64{0.1}, []float64{0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.B.Value, r.B.StdDev)
```

```text
0.1 0.001
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThinLensU`

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation. Use it when the inputs are measured.

**Call:** `func ThinLensU[T Float](focalLength Measured[T]) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | the focal length | Finite and not zero. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `ThinLens`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThinLens` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThinLensU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
```

```text
-10 0.1
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThinLensPropagate`

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func ThinLensPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `ThinLens` | the nominal inputs, in plain-call order (a matrix is a, b, c, d; a ray is height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `ThinLens`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThinLens` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThinLensPropagate([]float64{0.1}, []float64{0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
```

```text
-10 0.1
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RealTransferU`

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation. Use it when the inputs are measured.

**Call:** `func RealTransferU[T Float](distance Measured[T], ray MeasuredRay[T]) (RayResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `T` | length | the signed distance | Finite. |
| `ray` | `MeasuredRay[T]` | length and slope | the ray height and slope | Finite. |

**Result:** `RayResult[T]`, then an `error`. Each value is the result of `RealTransfer`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RealTransfer` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RealTransferU(paraxial.Measured[float64]{Value: 0.2, StdDev: 0.01}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, Slope: paraxial.Measured[float64]{Value: 0.1, StdDev: 0.02}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Height.Value, r.Height.StdDev)
```

```text
0.52 0.00412311
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RealTransferPropagate`

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func RealTransferPropagate[T Float](values, stdDevs []T, corr [][]T) (RayResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `RealTransfer` | the nominal inputs, in plain-call order (a matrix is a, b, c, d; a ray is height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `RayResult[T]`, then an `error`. Each value is the result of `RealTransfer`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RealTransfer` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RealTransferPropagate([]float64{0.2, 0.5, 0.1}, []float64{0.01, 0, 0.02}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Height.Value, r.Height.StdDev)
```

```text
0.52 0.00412311
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `TraceRayU`

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation. Use it when the inputs are measured.

**Call:** `func TraceRayU[T Float](m MeasuredMatrix[T], ray MeasuredRay[T]) (RayResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `MeasuredMatrix[T]` | none | the ray matrix, each entry measured | Finite. |
| `ray` | `MeasuredRay[T]` | length and slope | the ray height and slope | Finite. |

**Result:** `RayResult[T]`, then an `error`. Each value is the result of `TraceRay`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `TraceRay` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.TraceRayU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 0.003, StdDev: 0.0}, Slope: paraxial.Measured[float64]{Value: -0.01, StdDev: 0.0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Height.Value, r.Height.StdDev)
```

```text
-0.002 3e-05
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `TraceRayPropagate`

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func TraceRayPropagate[T Float](values, stdDevs []T, corr [][]T) (RayResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `TraceRay` | the nominal inputs, in plain-call order (a matrix is a, b, c, d; a ray is height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `RayResult[T]`, then an `error`. Each value is the result of `TraceRay`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `TraceRay` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.TraceRayPropagate([]float64{1.0, 0.5, -0.2, 1.1, 0.003, -0.01}, []float64{0.01, 0, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Height.Value, r.Height.StdDev)
```

```text
-0.002 3e-05
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `MatrixPowerU`

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation. Use it when the inputs are measured.

**Call:** `func MatrixPowerU[T Float](m MeasuredMatrix[T], n uint32) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `MeasuredMatrix[T]` | none | the ray matrix, each entry measured | Finite. |
| `n` | `uint32` | none | the exact power | As the plain call. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `MatrixPower`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `MatrixPower` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.MatrixPowerU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}}, 3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.A.Value, r.A.StdDev)
```

```text
0.69 0.028
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `MatrixPowerPropagate`

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func MatrixPowerPropagate[T Float](values, stdDevs []T, corr [][]T, n uint32) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `MatrixPower` | the nominal inputs, in plain-call order (a matrix is a, b, c, d; a ray is height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |
| `n` | `uint32` | none | the exact power | As the plain call. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `MatrixPower`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `MatrixPower` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.MatrixPowerPropagate([]float64{1.0, 0.5, -0.2, 1.1}, []float64{0.01, 0, 0, 0}, nil, 3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.A.Value, r.A.StdDev)
```

```text
0.69 0.028
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThickLensMatrixU`

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation. Use it when the inputs are measured.

**Call:** `func ThickLensMatrixU[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex Measured[T]) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature1, curvature2` | `T` | 1/length | the two surface curvatures | Finite. |
| `thickness` | `T` | length | the lens thickness | At least 0. |
| `lensIndex, mediumIndex` | `T` | none | the two refractive indices | Greater than 0. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `ThickLensMatrix`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThickLensMatrix` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThickLensMatrixU(paraxial.Measured[float64]{Value: 0.05, StdDev: 0.001}, paraxial.Measured[float64]{Value: -0.04, StdDev: 0.0}, paraxial.Measured[float64]{Value: 0.01, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
```

```text
-0.0449967 0.000499933
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThickLensMatrixPropagate`

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func ThickLensMatrixPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `ThickLensMatrix` | the nominal inputs, in plain-call order (a matrix is a, b, c, d; a ray is height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `ThickLensMatrix`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThickLensMatrix` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThickLensMatrixPropagate([]float64{0.05, -0.04, 0.01, 1.5, 1.0}, []float64{0.001, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
```

```text
-0.0449967 0.000499933
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThickLensFocalLengthU`

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation. Use it when the inputs are measured.

**Call:** `func ThickLensFocalLengthU[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature1, curvature2` | `T` | 1/length | the two surface curvatures | Finite. |
| `thickness` | `T` | length | the lens thickness | At least 0. |
| `lensIndex, mediumIndex` | `T` | none | the two refractive indices | Greater than 0. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `ThickLensFocalLength`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThickLensFocalLength` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThickLensFocalLengthU(paraxial.Measured[float64]{Value: 0.05, StdDev: 0.001}, paraxial.Measured[float64]{Value: -0.04, StdDev: 0.0}, paraxial.Measured[float64]{Value: 0.01, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
22.2239 0.246917
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThickLensFocalLengthPropagate`

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func ThickLensFocalLengthPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `ThickLensFocalLength` | the nominal inputs, in plain-call order (a matrix is a, b, c, d; a ray is height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `ThickLensFocalLength`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThickLensFocalLength` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThickLensFocalLengthPropagate([]float64{0.05, -0.04, 0.01, 1.5, 1.0}, []float64{0.001, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
22.2239 0.246917
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThinLensImageU`

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation. Use it when the inputs are measured.

**Call:** `func ThinLensImageU[T Float](focalLength, objectDistance Measured[T]) (ImageResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | the focal length | Finite and not zero. |
| `objectDistance` | `T` | length | the object distance | Finite. |

**Result:** `ImageResult[T]`, then an `error`. Each value is the result of `ThinLensImage`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThinLensImage` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThinLensImageU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001}, paraxial.Measured[float64]{Value: 0.3, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distance.Value, r.Distance.StdDev)
```

```text
0.15 0.00225
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThinLensImagePropagate`

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func ThinLensImagePropagate[T Float](values, stdDevs []T, corr [][]T) (ImageResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `ThinLensImage` | the nominal inputs, in plain-call order (a matrix is a, b, c, d; a ray is height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `ImageResult[T]`, then an `error`. Each value is the result of `ThinLensImage`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThinLensImage` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThinLensImagePropagate([]float64{0.1, 0.3}, []float64{0.001, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distance.Value, r.Distance.StdDev)
```

```text
0.15 0.00225
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `SecondarySpectrumU`

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation. Use it when the inputs are measured.

**Call:** `func SecondarySpectrumU[T Float](focalLength, partial1, abbe1, partial2, abbe2 Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | the focal length | Finite and not zero. |
| `partial1, partial2` | `T` | none | the partial dispersions | Finite. |
| `abbe1, abbe2` | `T` | none | the Abbe numbers | Not zero, and different. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `SecondarySpectrum`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `SecondarySpectrum` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.SecondarySpectrumU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.0}, paraxial.Measured[float64]{Value: 0.01, StdDev: 0.0}, paraxial.Measured[float64]{Value: 60.0, StdDev: 0.0}, paraxial.Measured[float64]{Value: 0.02, StdDev: 0.0}, paraxial.Measured[float64]{Value: 30.0, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
-3.33333e-05 1.11111e-07
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `SecondarySpectrumPropagate`

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func SecondarySpectrumPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `SecondarySpectrum` | the nominal inputs, in plain-call order (a matrix is a, b, c, d; a ray is height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `SecondarySpectrum`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `SecondarySpectrum` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.SecondarySpectrumPropagate([]float64{0.1, 0.01, 60.0, 0.02, 30.0}, []float64{0, 0, 0, 0, 0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
-3.33333e-05 1.11111e-07
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `MirrorSpotRadiiU`

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func MirrorSpotRadiiU[T Float](length, curvature1, curvature2, wavelength Measured[T]) (SpotRadiiResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `Measured[T]` | none | cavity length | Same as `MirrorSpotRadii`. |
| `curvature1` | `Measured[T]` | none | curvature of mirror 1 | Same as `MirrorSpotRadii`. |
| `curvature2` | `Measured[T]` | none | curvature of mirror 2 | Same as `MirrorSpotRadii`. |
| `wavelength` | `Measured[T]` | none | vacuum wavelength | Same as `MirrorSpotRadii`. |

**Result:** `SpotRadiiResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `MirrorSpotRadii`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `MirrorSpotRadii` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.MirrorSpotRadiiU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("Spot1 %.6g %.6g\n", r.Spot1.Value, r.Spot1.StdDev)
fmt.Printf("Spot2 %.6g %.6g\n", r.Spot2.Value, r.Spot2.StdDev)
```

```text
Spot1 0.000442197 2.94798e-07
Spot2 0.000442197 2.94798e-07
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `MirrorSpotRadiiPropagate`

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func MirrorSpotRadiiPropagate[T Float](values, stdDevs []T, corr [][]T) (SpotRadiiResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `MirrorSpotRadii` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `SpotRadiiResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `MirrorSpotRadii`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `MirrorSpotRadii` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.MirrorSpotRadiiPropagate([]float64{0.5, 1.0, 1.0, 1.064e-06}, []float64{0.001, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("Spot1 %.6g %.6g\n", r.Spot1.Value, r.Spot1.StdDev)
fmt.Printf("Spot2 %.6g %.6g\n", r.Spot2.Value, r.Spot2.StdDev)
```

```text
Spot1 0.000442197 2.94798e-07
Spot2 0.000442197 2.94798e-07
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ModeMatchingDistancesU`

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func ModeMatchingDistancesU[T Float](waistIn, waistOut, focalLength, wavelength, index Measured[T]) (DistanceResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistIn` | `Measured[T]` | none | input waist | Same as `ModeMatchingDistances`. |
| `waistOut` | `Measured[T]` | none | output waist | Same as `ModeMatchingDistances`. |
| `focalLength` | `Measured[T]` | none | focal length | Same as `ModeMatchingDistances`. |
| `wavelength` | `Measured[T]` | none | vacuum wavelength | Same as `ModeMatchingDistances`. |
| `index` | `Measured[T]` | none | index | Same as `ModeMatchingDistances`. |

**Result:** `DistanceResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `ModeMatchingDistances`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ModeMatchingDistances` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ModeMatchingDistancesU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 0.002, StdDev: 0}, paraxial.Measured[float64]{Value: 10.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("DistanceIn %.6g %.6g\n", r.DistanceIn.Value, r.DistanceIn.StdDev)
fmt.Printf("DistanceOut %.6g %.6g\n", r.DistanceOut.Value, r.DistanceOut.StdDev)
```

```text
DistanceIn 14.0351 0.0187456
DistanceOut 26.1404 0.247826
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ModeMatchingDistancesPropagate`

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func ModeMatchingDistancesPropagate[T Float](values, stdDevs []T, corr [][]T) (DistanceResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `ModeMatchingDistances` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `DistanceResult[T]`, then an `error`. Each field is a `Result[T]`; its value is the result of `ModeMatchingDistances`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ModeMatchingDistances` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ModeMatchingDistancesPropagate([]float64{0.001, 0.002, 10.0, 1.064e-06, 1.0}, []float64{1e-05, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("DistanceIn %.6g %.6g\n", r.DistanceIn.Value, r.DistanceIn.StdDev)
fmt.Printf("DistanceOut %.6g %.6g\n", r.DistanceOut.Value, r.DistanceOut.StdDev)
```

```text
DistanceIn 14.0351 0.0187456
DistanceOut 26.1404 0.247826
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `PartialDispersionU`

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation. Use it when the inputs are measured.

**Call:** `func PartialDispersionU[T Float](indexShort, indexLong, indexF, indexC Measured[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `indexShort` | `Measured[T]` | none | index at the short line | Same as `PartialDispersion`. |
| `indexLong` | `Measured[T]` | none | index at the long line | Same as `PartialDispersion`. |
| `indexF` | `Measured[T]` | none | index at the F line | Same as `PartialDispersion`. |
| `indexC` | `Measured[T]` | none | index at the C line | Same as `PartialDispersion`. |

**Result:** `Result[T]`, then an `error`. The value is the result of `PartialDispersion`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `PartialDispersion` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.PartialDispersionU(paraxial.Measured[float64]{Value: 1.5224, StdDev: 0.0001}, paraxial.Measured[float64]{Value: 1.5168, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5224, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5143, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.691358 0.0123457
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `PartialDispersionPropagate`

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func PartialDispersionPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `PartialDispersion` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. The value is the result of `PartialDispersion`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `PartialDispersion` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.PartialDispersionPropagate([]float64{1.5224, 1.5168, 1.5224, 1.5143}, []float64{0.0001, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.691358 0.0123457
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `SystemImageU`

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func SystemImageU[T Float](m paraxial.MeasuredMatrix[T], objectDistance Measured[T]) (ImageResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m`, `objectDistance` | `Measured[T]` | as `SystemImage` | the inputs of `SystemImage`, each with a standard deviation | As `SystemImage`. |

**Result:** `ImageResult[T]`, then an `error`. Each value is the result of `SystemImage`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `SystemImage` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.SystemImageU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1, StdDev: 0}, B: paraxial.Measured[float64]{Value: 0, StdDev: 0}, C: paraxial.Measured[float64]{Value: -2, StdDev: 0}, D: paraxial.Measured[float64]{Value: 1, StdDev: 0}}, paraxial.Measured[float64]{Value: 1, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distance.Value, r.Distance.StdDev)
```

```text
1 0.01
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `SystemImagePropagate`

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func SystemImagePropagate[T Float](values, stdDevs []T, corr [][]T) (ImageResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `SystemImage` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `ImageResult[T]`, then an `error`. Each value is the result of `SystemImage`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `SystemImage` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.SystemImagePropagate([]float64{1, 0, -2, 1, 1}, []float64{0, 0, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distance.Value, r.Distance.StdDev)
```

```text
1 0.01
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `CardinalPointsU`

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func CardinalPointsU[T Float](m MeasuredMatrix[T], indexIn, indexOut Measured[T]) (CardinalPointsResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m`, `indexIn`, `indexOut` | `Measured[T]` | as `CardinalPoints` | the inputs of `CardinalPoints`, each with a standard deviation | As `CardinalPoints`. |

**Result:** `CardinalPointsResult[T]`, then an `error`. Each value is the result of `CardinalPoints`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `CardinalPoints` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.CardinalPointsU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1, StdDev: 0}, B: paraxial.Measured[float64]{Value: 0, StdDev: 0}, C: paraxial.Measured[float64]{Value: -2, StdDev: 0.02}, D: paraxial.Measured[float64]{Value: 1, StdDev: 0}}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Power.Value, r.Power.StdDev)
```

```text
2 0.02
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `CardinalPointsPropagate`

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func CardinalPointsPropagate[T Float](values, stdDevs []T, corr [][]T) (CardinalPointsResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `CardinalPoints` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `CardinalPointsResult[T]`, then an `error`. Each value is the result of `CardinalPoints`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `CardinalPoints` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.CardinalPointsPropagate([]float64{1, 0, -2, 1, 1, 1}, []float64{0, 0, 0.02, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Power.Value, r.Power.StdDev)
```

```text
2 0.02
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `MatrixFromCardinalU`

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func MatrixFromCardinalU[T Float](power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut Measured[T]) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power`, `frontPrincipalPoint`, `backPrincipalPoint`, `indexIn`, `indexOut` | `Measured[T]` | as `MatrixFromCardinal` | the inputs of `MatrixFromCardinal`, each with a standard deviation | As `MatrixFromCardinal`. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `MatrixFromCardinal`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `MatrixFromCardinal` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.MatrixFromCardinalU(paraxial.Measured[float64]{Value: 2, StdDev: 0.02}, paraxial.Measured[float64]{Value: 0, StdDev: 0}, paraxial.Measured[float64]{Value: 0, StdDev: 0}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
```

```text
-2 0.02
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `MatrixFromCardinalPropagate`

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func MatrixFromCardinalPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `MatrixFromCardinal` | the nominal inputs, in plain-call order (a matrix is a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `MatrixResult[T]`, then an `error`. Each value is the result of `MatrixFromCardinal`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `MatrixFromCardinal` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.MatrixFromCardinalPropagate([]float64{2, 0, 0, 1, 1}, []float64{0.02, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
```

```text
-2 0.02
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `TransformQU`

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation. Use it when the inputs are measured.

**Call:** `func TransformQU[T Float](m MeasuredMatrix[T], q MeasuredComplex[T]) (QResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m | `Measured`-type | as `TransformQ` | a measured matrix and a measured q, each part with a standard deviation | As `TransformQ`. |

**Result:** `QResult[T]`, then an `error`. Each value is the result of `TransformQ`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `TransformQ` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.TransformQU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1, StdDev: 0}, B: paraxial.Measured[float64]{Value: 0, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.5, StdDev: 0}, D: paraxial.Measured[float64]{Value: 1, StdDev: 0}}, paraxial.MeasuredComplex[float64]{Re: paraxial.Measured[float64]{Value: 0, StdDev: 0.01}, Im: paraxial.Measured[float64]{Value: 1, StdDev: 0.01}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Re.Value, r.Re.StdDev)
```

```text
-0.4 0.008
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `TransformQPropagate`

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func TransformQPropagate[T Float](values, stdDevs []T, corr [][]T) (QResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `TransformQ` | the nominal inputs, in plain-call order (a, b, c, d, q.re, q.im) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `QResult[T]`, then an `error`. Each value is the result of `TransformQ`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `TransformQ` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.TransformQPropagate([]float64{1, 0, -0.5, 1, 0, 1}, []float64{0, 0, 0, 0, 0.01, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Re.Value, r.Re.StdDev)
```

```text
-0.4 0.008
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ModeOverlapU`

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation. Use it when the inputs are measured.

**Call:** `func ModeOverlapU[T Float](q1, q2 MeasuredComplex[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| q1 | `Measured`-type | as `ModeOverlap` | two measured beam parameters, each part with a standard deviation | As `ModeOverlap`. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `ModeOverlap`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ModeOverlap` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ModeOverlapU(paraxial.MeasuredComplex[float64]{Re: paraxial.Measured[float64]{Value: 0, StdDev: 0.01}, Im: paraxial.Measured[float64]{Value: 1, StdDev: 0.01}}, paraxial.MeasuredComplex[float64]{Re: paraxial.Measured[float64]{Value: 0.5, StdDev: 0}, Im: paraxial.Measured[float64]{Value: 1.5, StdDev: 0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.923077 0.00256015
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ModeOverlapPropagate`

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func ModeOverlapPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `ModeOverlap` | the nominal inputs, in plain-call order (q1.re, q1.im, q2.re, q2.im) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `ModeOverlap`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ModeOverlap` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ModeOverlapPropagate([]float64{0, 1, 0.5, 1.5}, []float64{0.01, 0.01, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.923077 0.00256015
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RoundTripQU`

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation. Use it when the inputs are measured.

**Call:** `func RoundTripQU[T Float](m MeasuredMatrix[T]) (QResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m | `Measured`-type | as `RoundTripQ` | a measured round-trip matrix, each part with a standard deviation | As `RoundTripQ`. |

**Result:** `QResult[T]`, then an `error`. Each value is the result of `RoundTripQ`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RoundTripQ` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RoundTripQU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 0.6, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.4, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.8, StdDev: 0}, D: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Im.Value, r.Im.StdDev)
```

```text
0.477237 0.00268557
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RoundTripQPropagate`

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func RoundTripQPropagate[T Float](values, stdDevs []T, corr [][]T) (QResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `RoundTripQ` | the nominal inputs, in plain-call order (a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `QResult[T]`, then an `error`. Each value is the result of `RoundTripQ`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RoundTripQ` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RoundTripQPropagate([]float64{0.6, 0.4, -0.8, 0.5}, []float64{0.01, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Im.Value, r.Im.StdDev)
```

```text
0.477237 0.00268557
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RoundTripGouyU`

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation. Use it when the inputs are measured.

**Call:** `func RoundTripGouyU[T Float](m MeasuredMatrix[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m | `Measured`-type | as `RoundTripGouy` | a measured round-trip matrix, each part with a standard deviation | As `RoundTripGouy`. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `RoundTripGouy`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RoundTripGouy` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RoundTripGouyU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 0.6, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.4, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.8, StdDev: 0}, D: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.988432 0.00846668
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RoundTripGouyPropagate`

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func RoundTripGouyPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `RoundTripGouy` | the nominal inputs, in plain-call order (a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `RoundTripGouy`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RoundTripGouy` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RoundTripGouyPropagate([]float64{0.6, 0.4, -0.8, 0.5}, []float64{0.01, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.988432 0.00846668
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RoundTripStabilityU`

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation. Use it when the inputs are measured.

**Call:** `func RoundTripStabilityU[T Float](m MeasuredMatrix[T]) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m | `Measured`-type | as `RoundTripStability` | a measured round-trip matrix, each part with a standard deviation | As `RoundTripStability`. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `RoundTripStability`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RoundTripStability` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RoundTripStabilityU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 0.6, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.4, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.8, StdDev: 0}, D: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.55 0.00707107
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RoundTripStabilityPropagate`

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func RoundTripStabilityPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `RoundTripStability` | the nominal inputs, in plain-call order (a, b, c, d) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `Result[T]`, then an `error`. Each value is the result of `RoundTripStability`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RoundTripStability` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RoundTripStabilityPropagate([]float64{0.6, 0.4, -0.8, 0.5}, []float64{0.01, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
```

```text
0.55 0.00707107
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `SurfaceSeidelU`

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation. Use it when the inputs are measured.

**Call:** `func SurfaceSeidelU[T Float](curvature, indexBefore, indexAfter Measured[T], marginal, chief MeasuredRay[T]) (SeidelResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| inputs | `Measured`-type | as `SurfaceSeidel` | the inputs of `SurfaceSeidel` (curvature, index before, index after, marginal height, marginal slope, chief height, chief slope), each with a standard deviation | As `SurfaceSeidel`. |

**Result:** `SeidelResult[T]`, then an `error`. Each value is the result of `SurfaceSeidel`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `SurfaceSeidel` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.SurfaceSeidelU(paraxial.Measured[float64]{Value: 0.01, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 10, StdDev: 0}, Slope: paraxial.Measured[float64]{Value: 0.02, StdDev: 0}}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 3, StdDev: 0}, Slope: paraxial.Measured[float64]{Value: -0.1, StdDev: 0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Spherical.Value, r.Spherical.StdDev)
```

```text
0.0048 0.00112
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `SurfaceSeidelPropagate`

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func SurfaceSeidelPropagate[T Float](values, stdDevs []T, corr [][]T) (SeidelResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `SurfaceSeidel` | the nominal inputs, in plain-call order (curvature, index before, index after, marginal height, marginal slope, chief height, chief slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `SeidelResult[T]`, then an `error`. Each value is the result of `SurfaceSeidel`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `SurfaceSeidel` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.SurfaceSeidelPropagate([]float64{0.01, 1, 1.5, 10, 0.02, 3, -0.1}, []float64{0.001, 0, 0, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Spherical.Value, r.Spherical.StdDev)
```

```text
0.0048 0.00112
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `StopShiftSeidelU`

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation. Use it when the inputs are measured.

**Call:** `func StopShiftSeidelU[T Float](sums MeasuredSeidelSums[T], e Measured[T]) (SeidelResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| inputs | `Measured`-type | as `StopShiftSeidel` | the inputs of `StopShiftSeidel` (the five sums (spherical, coma, astigmatism, Petzval, distortion) and e), each with a standard deviation | As `StopShiftSeidel`. |

**Result:** `SeidelResult[T]`, then an `error`. Each value is the result of `StopShiftSeidel`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `StopShiftSeidel` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.StopShiftSeidelU(paraxial.MeasuredSeidelSums[float64]{Spherical: paraxial.Measured[float64]{Value: 0.3, StdDev: 0}, Coma: paraxial.Measured[float64]{Value: -0.4, StdDev: 0}, Astigmatism: paraxial.Measured[float64]{Value: 0.5, StdDev: 0}, Petzval: paraxial.Measured[float64]{Value: 0.6, StdDev: 0}, Distortion: paraxial.Measured[float64]{Value: -0.7, StdDev: 0}}, paraxial.Measured[float64]{Value: 0.2, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distortion.Value, r.Distortion.StdDev)
```

```text
-0.3256 0.01656
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `StopShiftSeidelPropagate`

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func StopShiftSeidelPropagate[T Float](values, stdDevs []T, corr [][]T) (SeidelResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `StopShiftSeidel` | the nominal inputs, in plain-call order (the five sums (spherical, coma, astigmatism, Petzval, distortion) and e) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `SeidelResult[T]`, then an `error`. Each value is the result of `StopShiftSeidel`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `StopShiftSeidel` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.StopShiftSeidelPropagate([]float64{0.3, -0.4, 0.5, 0.6, -0.7, 0.2}, []float64{0, 0, 0, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distortion.Value, r.Distortion.StdDev)
```

```text
-0.3256 0.01656
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThinLensSeidelU`

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation. Use it when the inputs are measured.

**Call:** `func ThinLensSeidelU[T Float](power, lensIndex, shape, position, height, lagrange Measured[T]) (SeidelResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| inputs | `Measured`-type | as `ThinLensSeidel` | the inputs of `ThinLensSeidel` (power, lens index, shape, position, height, Lagrange invariant), each with a standard deviation | As `ThinLensSeidel`. |

**Result:** `SeidelResult[T]`, then an `error`. Each value is the result of `ThinLensSeidel`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThinLensSeidel` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThinLensSeidelU(paraxial.Measured[float64]{Value: 0.8, StdDev: 0}, paraxial.Measured[float64]{Value: 1.6, StdDev: 0.02}, paraxial.Measured[float64]{Value: 0.3, StdDev: 0}, paraxial.Measured[float64]{Value: -0.2, StdDev: 0}, paraxial.Measured[float64]{Value: 0.7, StdDev: 0}, paraxial.Measured[float64]{Value: 0.4, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Spherical.Value, r.Spherical.StdDev)
```

```text
0.22108 0.00963584
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `ThinLensSeidelPropagate`

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func ThinLensSeidelPropagate[T Float](values, stdDevs []T, corr [][]T) (SeidelResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `ThinLensSeidel` | the nominal inputs, in plain-call order (power, lens index, shape, position, height, Lagrange invariant) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `SeidelResult[T]`, then an `error`. Each value is the result of `ThinLensSeidel`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `ThinLensSeidel` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.ThinLensSeidelPropagate([]float64{0.8, 1.6, 0.3, -0.2, 0.7, 0.4}, []float64{0, 0.02, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Spherical.Value, r.Spherical.StdDev)
```

```text
0.22108 0.00963584
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `WaistAfterSystemU`

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result and its standard deviation. Use it when the inputs are measured.

**Call:** `func WaistAfterSystemU[T Float](m MeasuredMatrix[T], waistRadius, waistPosition, wavelength, indexIn, indexOut Measured[T]) (WaistResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m | `Measured`-type | as `WaistAfterSystem` | a measured matrix, input waist, wavelength and indices, each part with a standard deviation | As `WaistAfterSystem`. |

**Result:** `WaistResult[T]`, then an `error`. Each value is the result of `WaistAfterSystem`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `WaistAfterSystem` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.WaistAfterSystemU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1, StdDev: 0}, B: paraxial.Measured[float64]{Value: 0.3, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.5, StdDev: 0}, D: paraxial.Measured[float64]{Value: 0.9, StdDev: 0}}, paraxial.Measured[float64]{Value: 1, StdDev: 0.01}, paraxial.Measured[float64]{Value: 0.2, StdDev: 0}, paraxial.Measured[float64]{Value: 0.6, StdDev: 0}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1.2, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Radius.Value, r.Radius.StdDev)
```

```text
0.333781 0.00248783
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `WaistAfterSystemPropagate`

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func WaistAfterSystemPropagate[T Float](values, stdDevs []T, corr [][]T) (WaistResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `WaistAfterSystem` | the nominal inputs, in plain-call order (a, b, c, d, waist radius, waist position, wavelength, index in, index out) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `WaistResult[T]`, then an `error`. Each value is the result of `WaistAfterSystem`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `WaistAfterSystem` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.WaistAfterSystemPropagate([]float64{1, 0.3, -0.5, 0.9, 1, 0.2, 0.6, 1, 1.2}, []float64{0, 0, 0, 0, 0.01, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Radius.Value, r.Radius.StdDev)
```

```text
0.333781 0.00248783
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RealRefractU`

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation. Use it when the inputs are measured.

**Call:** `func RealRefractU[T Float](curvature, indexBefore, indexAfter Measured[T], ray MeasuredRay[T]) (RayResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| curvature | `Measured`-type | as `RealRefract` | a measured curvature, two indices and a ray, each part with a standard deviation | As `RealRefract`. |

**Result:** `RayResult[T]`, then an `error`. Each value is the result of `RealRefract`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives, and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RealRefract` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RealRefractU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 0.3, StdDev: 0}, Slope: paraxial.Measured[float64]{Value: 0.1, StdDev: 0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Slope.Value, r.Slope.StdDev)
```

```text
0.0148799 0.00106421
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.

### `RealRefractPropagate`

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**Call:** `func RealRefractPropagate[T Float](values, stdDevs []T, corr [][]T) (RayResult[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | as `RealRefract` | the nominal inputs, in plain-call order (curvature, index before, index after, height, slope) | One element for each input. |
| `stdDevs` | `[]T` | as the inputs | the standard deviation of each input | Finite and at least 0. |
| `corr` | `[][]T` | none | the correlation matrix, or `nil` for no link | Symmetric, diagonal 1, positive semidefinite. |

**Result:** `RayResult[T]`, then an `error`. Each value is the result of `RealRefract`. `StdDev` is the standard deviation, `Gradient` holds the partial derivatives (complete), and `Warning` is set to `near_limit` when an input is within 2 standard deviations of the edge of its range. An output with no correct standard deviation has NaN and an `Err`.

**Errors:** The error of `RealRefract` for an input it refuses (`*paraxial.InvalidInputError`, `*paraxial.NoValueError`). `*paraxial.BadStdDevError` for a standard deviation that is negative, infinite or NaN. `*paraxial.BadCorrelationError` for a bad correlation matrix. `*paraxial.UnavailableError` when no derivative is finite, or when the matrix B or the denominator of the q law is within 2 standard deviations of 0. Use `errors.As` to read each one.

**Example:**

```go
r, err := paraxial.RealRefractPropagate([]float64{0.5, 1, 1.5, 0.3, 0.1}, []float64{0.01, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Slope.Value, r.Slope.StdDev)
```

```text
0.0148799 0.00106421
```

**Method:** The derivatives are exact. The standard deviation is the square root of the sum of the products of two gradient entries, two standard deviations and their correlation.


## Errors

A computing function returns its result and an error. The error is nil when the call worked. Read the result only when the error is nil.

- `ErrInvalidInput` is the error for an input that is not finite or is out of its range. The concrete type is `*paraxial.InvalidInputError`. Its fields are `Name` (the input name, in the spelling of the Rust crate, for example `focal_length`) and `Reason`. The function checks the inputs in argument order and reports the first fault.
- `ErrNoValue` means the function cannot return a finite result. `StopShiftSeidel` also uses this error for nonfinite input sums. The concrete type is `*paraxial.NoValueError`. Its field is `Reason`.

Test an error with `errors.Is`, also through wrapped errors:

```go
if errors.Is(err, paraxial.ErrInvalidInput) {
	// an input is wrong
}
```

Read the details with `errors.As`:

```go
var detail *paraxial.InvalidInputError
if errors.As(err, &detail) {
	fmt.Println(detail.Name, detail.Reason)
}
```

The error text is `invalid input {name}: {reason}` or `no value: {reason}`.

## Number types

- `Float` is the set of supported types: `float32`, `float64` and named types of them. Each function takes a type argument `T`. Go infers it from the arguments. Name it when Go cannot infer it, for example `paraxial.RayMatrixIdentity[float32]()`.
- Plain numbers such as `0.5` are `float64`. Write `float32(0.5)` or use typed variables to work in single precision. Stored intermediate values and results use type `T`. Single precision has less range and precision than double precision.
- Go computes `float32` transcendental operations (for example `sin` and `exp`) in `float64` and rounds the result back to `float32`.
- Whole-number inputs have the types `uint32` (for `n`, `m`, `p`) and `int32` (for `l`).
- The value types are `RayMatrix[T]` (fields `A`, `B`, `C`, `D`), `Ray[T]` (`Height`, `Slope`), `Complex[T]` (`Re`, `Im`), `Waist[T]` (`Radius`, `Position`), `Image[T]` (`Distance`, `Magnification`), `CardinalPoints[T]` and `SeidelSums[T]`. Their fields are exported.
- Make values with `NewRayMatrix`, `RayMatrixIdentity`, `NewRay`, `NewComplex` and `NewWaist`. They do no checks and give no error.
- Units: choose one length unit. Curvature, gradient and optical power are 1 per length. Indices, magnification, overlap, Abbe numbers, partial dispersions and the shape and position factors have no unit. In a ray matrix, `A` and `D` have no unit, `B` is a length and `C` is 1 per length.
- `Version` is the version string of the Rust crate.

## Accuracy

The Go functions follow the steps of the Rust code. The `math` functions of Go are not the `libm` functions of Rust, so results can differ in the last bits. They are not bit-identical.

The Go tests compare every result with a reference value that mpmath (60 digits) calculated, for 1,136 `float64` rows and 1,120 `float32` rows of value tests, and they check every error row. Each result must be inside the bound of its row: |y − o| ≤ 16 eps scale, where y is the result and o is the reference value. The value eps is 2⁻⁵² for `float64` and 2⁻²³ for `float32`. The scale includes the sensitivity to the inputs.

The largest error that the validation report of the Rust core shows is 0.927 of the bound for `float64` and 0.770 for `float32`. The Go tests do not record a separate largest value. They only check that each result is inside its bound. This is not a promise of one relative error for all inputs.

## Release notes

The newest entry is first. See the module [change list](CHANGELOG.md) for Go release details.

- **0.1.1 (2026-12-12), repository:** the Go package is in the repository. It has ray transfer matrices, ray tracing and system matrices. It has Gaussian beam functions, the q law and mode matching. It has two-mirror cavity functions, thick and thin lens, cardinal point and imaging functions, chromatic functions and Seidel sums. The errors work with `errors.Is` and `errors.As`. Build it from a checkout, as the Install section shows.
- **0.1.0 (2026-12-08), Rust crate:** the first release of the crate on crates.io, with 25 functions in `f32` and `f64`. The Go package has these 25 functions and 24 more.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).


## Technical notes

Use these relations for rays close to the optical axis and small angles.
They do not model full lens design, glass dispersion tables, or large-angle beam propagation.
`RealRefract` and `RealTransfer` trace a real ray with a tangent slope.
The Gaussian and Seidel calculations still use their stated approximations.

Go uses its standard `math` package.
Products that feed a sum use `T(x*y) + z` to round the product before the sum.
This prevents a fused multiply-add operation (FMA) from changing that rounding.

The optional package `ricemath.com/paraxial/cgo` calls the Rust C library.
Use it when you need the Rust result for a function that the C library provides.
It needs a C compiler, the static library, and the `ricemath_capi` build tag.
See the [Go build guide](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
