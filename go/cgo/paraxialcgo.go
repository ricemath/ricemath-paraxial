//go:build cgo

package paraxialcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm
#include "ricemath_paraxial.h"
*/
import "C"

import (
	"fmt"
	"strings"

	p "github.com/ricemath/ricemath-paraxial-rust/go"
)

// Each invocation owns its output and detail; no pointer is retained by C.
func result(code C.int32_t, detail *C.rm_paraxial_error_detail, names string) error {
	if code == C.RM_PARAXIAL_OK {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	switch C.rm_paraxial_error_kind(code) {
	case C.RM_PARAXIAL_INVALID_INPUT:
		name := C.GoString(&detail.field[0])
		args, position := strings.Fields(names), int(code>>8)-1
		if name == "" && position >= 0 && position < len(args) {
			name = args[position]
		}
		return &p.InvalidInputError{Name: name, Reason: reason}
	case C.RM_PARAXIAL_NO_VALUE:
		return &p.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("paraxial cgo: %s (status %d): %s", C.GoString(C.rm_paraxial_error_kind_name(code)), int32(code), reason)
	}
}

func rayMatrix64(v C.rm_paraxial_ray_matrix) p.RayMatrix[float64] {
	return p.RayMatrix[float64]{A: float64(v.a), B: float64(v.b), C: float64(v.c), D: float64(v.d)}
}

func ray64(v C.rm_paraxial_ray) p.Ray[float64] {
	return p.Ray[float64]{Height: float64(v.height), Slope: float64(v.slope)}
}

func complex64(v C.rm_paraxial_complex) p.Complex[float64] {
	return p.Complex[float64]{Re: float64(v.re), Im: float64(v.im)}
}

func waist64(v C.rm_paraxial_waist) p.Waist[float64] {
	return p.Waist[float64]{Radius: float64(v.radius), Position: float64(v.position)}
}

func image64(v C.rm_paraxial_image) p.Image[float64] {
	return p.Image[float64]{Distance: float64(v.distance), Magnification: float64(v.magnification)}
}

func cardinalPointsResult64(v C.rm_paraxial_cardinal_points_result) p.CardinalPoints[float64] {
	return p.CardinalPoints[float64]{Power: float64(v.power), FrontFocalPoint: float64(v.front_focal_point), BackFocalPoint: float64(v.back_focal_point), FrontPrincipalPoint: float64(v.front_principal_point), BackPrincipalPoint: float64(v.back_principal_point), FrontNodalPoint: float64(v.front_nodal_point), BackNodalPoint: float64(v.back_nodal_point)}
}

func seidelSums64(v C.rm_paraxial_seidel_sums) p.SeidelSums[float64] {
	return p.SeidelSums[float64]{Spherical: float64(v.spherical), Coma: float64(v.coma), Astigmatism: float64(v.astigmatism), Petzval: float64(v.petzval), Distortion: float64(v.distortion)}
}

// Propagation calls the Rust propagation function with 64-bit values.
func Propagation(distance float64) (p.RayMatrix[float64], error) {
	var out C.rm_paraxial_ray_matrix
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_propagation(C.double(distance), &out, &detail)
	return rayMatrix64(out), result(code, &detail, "distance")
}

// ThinLens calls the Rust thin_lens function with 64-bit values.
func ThinLens(focalLength float64) (p.RayMatrix[float64], error) {
	var out C.rm_paraxial_ray_matrix
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_thin_lens(C.double(focalLength), &out, &detail)
	return rayMatrix64(out), result(code, &detail, "focal_length")
}

// CurvedMirror calls the Rust curved_mirror function with 64-bit values.
func CurvedMirror(curvature float64) (p.RayMatrix[float64], error) {
	var out C.rm_paraxial_ray_matrix
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_curved_mirror(C.double(curvature), &out, &detail)
	return rayMatrix64(out), result(code, &detail, "curvature")
}

// CurvedInterface calls the Rust curved_interface function with 64-bit values.
func CurvedInterface(curvature float64, indexBefore float64, indexAfter float64) (p.RayMatrix[float64], error) {
	var out C.rm_paraxial_ray_matrix
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_curved_interface(C.double(curvature), C.double(indexBefore), C.double(indexAfter), &out, &detail)
	return rayMatrix64(out), result(code, &detail, "curvature index_before index_after")
}

// Compose calls the Rust compose function with 64-bit values.
func Compose(second p.RayMatrix[float64], first p.RayMatrix[float64]) (p.RayMatrix[float64], error) {
	var out C.rm_paraxial_ray_matrix
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_compose(&C.rm_paraxial_ray_matrix{C.double(second.A), C.double(second.B), C.double(second.C), C.double(second.D)}, &C.rm_paraxial_ray_matrix{C.double(first.A), C.double(first.B), C.double(first.C), C.double(first.D)}, &out, &detail)
	return rayMatrix64(out), result(code, &detail, "second first")
}

// TraceRay calls the Rust trace_ray function with 64-bit values.
func TraceRay(m p.RayMatrix[float64], ray p.Ray[float64]) (p.Ray[float64], error) {
	var out C.rm_paraxial_ray
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_trace_ray(&C.rm_paraxial_ray_matrix{C.double(m.A), C.double(m.B), C.double(m.C), C.double(m.D)}, &C.rm_paraxial_ray{C.double(ray.Height), C.double(ray.Slope)}, &out, &detail)
	return ray64(out), result(code, &detail, "m ray")
}

// Determinant calls the Rust determinant function with 64-bit values.
func Determinant(m p.RayMatrix[float64]) (float64, error) {
	var out C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_determinant(&C.rm_paraxial_ray_matrix{C.double(m.A), C.double(m.B), C.double(m.C), C.double(m.D)}, &out, &detail)
	return float64(out), result(code, &detail, "m")
}

// RayleighRange calls the Rust rayleigh_range function with 64-bit values.
func RayleighRange(waistRadius float64, wavelength float64, index float64) (float64, error) {
	var out C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_rayleigh_range(C.double(waistRadius), C.double(wavelength), C.double(index), &out, &detail)
	return float64(out), result(code, &detail, "waist_radius wavelength index")
}

// BeamRadius calls the Rust beam_radius function with 64-bit values.
func BeamRadius(waistRadius float64, rayleighRange float64, z float64) (float64, error) {
	var out C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_beam_radius(C.double(waistRadius), C.double(rayleighRange), C.double(z), &out, &detail)
	return float64(out), result(code, &detail, "waist_radius rayleigh_range z")
}

// WavefrontCurvature calls the Rust wavefront_curvature function with 64-bit values.
func WavefrontCurvature(rayleighRange float64, z float64) (float64, error) {
	var out C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_wavefront_curvature(C.double(rayleighRange), C.double(z), &out, &detail)
	return float64(out), result(code, &detail, "rayleigh_range z")
}

// GouyPhase calls the Rust gouy_phase function with 64-bit values.
func GouyPhase(rayleighRange float64, z float64) (float64, error) {
	var out C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_gouy_phase(C.double(rayleighRange), C.double(z), &out, &detail)
	return float64(out), result(code, &detail, "rayleigh_range z")
}

// DivergenceHalfAngle calls the Rust divergence_half_angle function with 64-bit values.
func DivergenceHalfAngle(waistRadius float64, wavelength float64, index float64) (float64, error) {
	var out C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_divergence_half_angle(C.double(waistRadius), C.double(wavelength), C.double(index), &out, &detail)
	return float64(out), result(code, &detail, "waist_radius wavelength index")
}

// WaistFromBeam calls the Rust waist_from_beam function with 64-bit values.
func WaistFromBeam(beamRadius float64, curvature float64, wavelength float64, index float64) (p.Waist[float64], error) {
	var out C.rm_paraxial_waist
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_waist_from_beam(C.double(beamRadius), C.double(curvature), C.double(wavelength), C.double(index), &out, &detail)
	return waist64(out), result(code, &detail, "beam_radius curvature wavelength index")
}

// TransformQ calls the Rust transform_q function with 64-bit values.
func TransformQ(m p.RayMatrix[float64], q p.Complex[float64]) (p.Complex[float64], error) {
	var out C.rm_paraxial_complex
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_transform_q(&C.rm_paraxial_ray_matrix{C.double(m.A), C.double(m.B), C.double(m.C), C.double(m.D)}, &C.rm_paraxial_complex{C.double(q.Re), C.double(q.Im)}, &out, &detail)
	return complex64(out), result(code, &detail, "m q")
}

// WaistAfterSystem calls the Rust waist_after_system function with 64-bit values.
func WaistAfterSystem(m p.RayMatrix[float64], waist p.Waist[float64], wavelength float64, indexIn float64, indexOut float64) (p.Waist[float64], error) {
	var out C.rm_paraxial_waist
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_waist_after_system(&C.rm_paraxial_ray_matrix{C.double(m.A), C.double(m.B), C.double(m.C), C.double(m.D)}, &C.rm_paraxial_waist{C.double(waist.Radius), C.double(waist.Position)}, C.double(wavelength), C.double(indexIn), C.double(indexOut), &out, &detail)
	return waist64(out), result(code, &detail, "m waist wavelength index_in index_out")
}

// GParameter calls the Rust g_parameter function with 64-bit values.
func GParameter(length float64, curvature float64) (float64, error) {
	var out C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_g_parameter(C.double(length), C.double(curvature), &out, &detail)
	return float64(out), result(code, &detail, "length curvature")
}

// CavityWaist calls the Rust cavity_waist function with 64-bit values.
func CavityWaist(length float64, curvature1 float64, curvature2 float64, wavelength float64) (p.Waist[float64], error) {
	var out C.rm_paraxial_waist
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_cavity_waist(C.double(length), C.double(curvature1), C.double(curvature2), C.double(wavelength), &out, &detail)
	return waist64(out), result(code, &detail, "length curvature_1 curvature_2 wavelength")
}

// GouyPhaseOnePass calls the Rust gouy_phase_one_pass function with 64-bit values.
func GouyPhaseOnePass(length float64, curvature1 float64, curvature2 float64) (float64, error) {
	var out C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_gouy_phase_one_pass(C.double(length), C.double(curvature1), C.double(curvature2), &out, &detail)
	return float64(out), result(code, &detail, "length curvature_1 curvature_2")
}

// ThickLensMatrix calls the Rust thick_lens_matrix function with 64-bit values.
func ThickLensMatrix(curvature1 float64, curvature2 float64, thickness float64, lensIndex float64, mediumIndex float64) (p.RayMatrix[float64], error) {
	var out C.rm_paraxial_ray_matrix
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_thick_lens_matrix(C.double(curvature1), C.double(curvature2), C.double(thickness), C.double(lensIndex), C.double(mediumIndex), &out, &detail)
	return rayMatrix64(out), result(code, &detail, "curvature_1 curvature_2 thickness lens_index medium_index")
}

// ThickLensFocalLength calls the Rust thick_lens_focal_length function with 64-bit values.
func ThickLensFocalLength(curvature1 float64, curvature2 float64, thickness float64, lensIndex float64, mediumIndex float64) (float64, error) {
	var out C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_thick_lens_focal_length(C.double(curvature1), C.double(curvature2), C.double(thickness), C.double(lensIndex), C.double(mediumIndex), &out, &detail)
	return float64(out), result(code, &detail, "curvature_1 curvature_2 thickness lens_index medium_index")
}

// ThinLensImage calls the Rust thin_lens_image function with 64-bit values.
func ThinLensImage(focalLength float64, objectDistance float64) (p.Image[float64], error) {
	var out C.rm_paraxial_image
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_thin_lens_image(C.double(focalLength), C.double(objectDistance), &out, &detail)
	return image64(out), result(code, &detail, "focal_length object_distance")
}

// NewCardinalPoints calls the Rust cardinal_points function with 64-bit values.
func NewCardinalPoints(m p.RayMatrix[float64], indexIn float64, indexOut float64) (p.CardinalPoints[float64], error) {
	var out C.rm_paraxial_cardinal_points_result
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_cardinal_points(&C.rm_paraxial_ray_matrix{C.double(m.A), C.double(m.B), C.double(m.C), C.double(m.D)}, C.double(indexIn), C.double(indexOut), &out, &detail)
	return cardinalPointsResult64(out), result(code, &detail, "m index_in index_out")
}

// SurfaceSeidel calls the Rust surface_seidel function with 64-bit values.
func SurfaceSeidel(curvature float64, indexBefore float64, indexAfter float64, marginal p.Ray[float64], chief p.Ray[float64]) (p.SeidelSums[float64], error) {
	var out C.rm_paraxial_seidel_sums
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_surface_seidel(C.double(curvature), C.double(indexBefore), C.double(indexAfter), &C.rm_paraxial_ray{C.double(marginal.Height), C.double(marginal.Slope)}, &C.rm_paraxial_ray{C.double(chief.Height), C.double(chief.Slope)}, &out, &detail)
	return seidelSums64(out), result(code, &detail, "curvature index_before index_after marginal chief")
}

// MirrorSpotRadii calls the Rust mirror_spot_radii function with 64-bit values.
func MirrorSpotRadii(length float64, curvature1 float64, curvature2 float64, wavelength float64) (float64, float64, error) {
	var out_mirror_1 C.double
	var out_mirror_2 C.double
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_mirror_spot_radii(C.double(length), C.double(curvature1), C.double(curvature2), C.double(wavelength), &out_mirror_1, &out_mirror_2, &detail)
	return float64(out_mirror_1), float64(out_mirror_2), result(code, &detail, "length curvature_1 curvature_2 wavelength")
}

// SystemMatrix calls the Rust system_matrix function with 64-bit values.
func SystemMatrix(elements []p.RayMatrix[float64]) (p.RayMatrix[float64], error) {
	var cElements [C.RM_PARAXIAL_MAX_ELEMENTS]C.rm_paraxial_ray_matrix
	for i, v := range elements[:min(len(elements), len(cElements))] {
		cElements[i] = C.rm_paraxial_ray_matrix{C.double(v.A), C.double(v.B), C.double(v.C), C.double(v.D)}
	}
	var out C.rm_paraxial_ray_matrix
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_system_matrix(&cElements[0], C.size_t(len(elements)), &out, &detail)
	return rayMatrix64(out), result(code, &detail, "elements elements_len")
}

func rayMatrix32(v C.rm_paraxial_ray_matrix_f32) p.RayMatrix[float32] {
	return p.RayMatrix[float32]{A: float32(v.a), B: float32(v.b), C: float32(v.c), D: float32(v.d)}
}

func ray32(v C.rm_paraxial_ray_f32) p.Ray[float32] {
	return p.Ray[float32]{Height: float32(v.height), Slope: float32(v.slope)}
}

func complex32(v C.rm_paraxial_complex_f32) p.Complex[float32] {
	return p.Complex[float32]{Re: float32(v.re), Im: float32(v.im)}
}

func waist32(v C.rm_paraxial_waist_f32) p.Waist[float32] {
	return p.Waist[float32]{Radius: float32(v.radius), Position: float32(v.position)}
}

func image32(v C.rm_paraxial_image_f32) p.Image[float32] {
	return p.Image[float32]{Distance: float32(v.distance), Magnification: float32(v.magnification)}
}

func cardinalPointsResult32(v C.rm_paraxial_cardinal_points_result_f32) p.CardinalPoints[float32] {
	return p.CardinalPoints[float32]{Power: float32(v.power), FrontFocalPoint: float32(v.front_focal_point), BackFocalPoint: float32(v.back_focal_point), FrontPrincipalPoint: float32(v.front_principal_point), BackPrincipalPoint: float32(v.back_principal_point), FrontNodalPoint: float32(v.front_nodal_point), BackNodalPoint: float32(v.back_nodal_point)}
}

func seidelSums32(v C.rm_paraxial_seidel_sums_f32) p.SeidelSums[float32] {
	return p.SeidelSums[float32]{Spherical: float32(v.spherical), Coma: float32(v.coma), Astigmatism: float32(v.astigmatism), Petzval: float32(v.petzval), Distortion: float32(v.distortion)}
}

// PropagationF32 calls the Rust propagation function with 32-bit values.
func PropagationF32(distance float32) (p.RayMatrix[float32], error) {
	var out C.rm_paraxial_ray_matrix_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_propagation_f32(C.float(distance), &out, &detail)
	return rayMatrix32(out), result(code, &detail, "distance")
}

// ThinLensF32 calls the Rust thin_lens function with 32-bit values.
func ThinLensF32(focalLength float32) (p.RayMatrix[float32], error) {
	var out C.rm_paraxial_ray_matrix_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_thin_lens_f32(C.float(focalLength), &out, &detail)
	return rayMatrix32(out), result(code, &detail, "focal_length")
}

// CurvedMirrorF32 calls the Rust curved_mirror function with 32-bit values.
func CurvedMirrorF32(curvature float32) (p.RayMatrix[float32], error) {
	var out C.rm_paraxial_ray_matrix_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_curved_mirror_f32(C.float(curvature), &out, &detail)
	return rayMatrix32(out), result(code, &detail, "curvature")
}

// CurvedInterfaceF32 calls the Rust curved_interface function with 32-bit values.
func CurvedInterfaceF32(curvature float32, indexBefore float32, indexAfter float32) (p.RayMatrix[float32], error) {
	var out C.rm_paraxial_ray_matrix_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_curved_interface_f32(C.float(curvature), C.float(indexBefore), C.float(indexAfter), &out, &detail)
	return rayMatrix32(out), result(code, &detail, "curvature index_before index_after")
}

// ComposeF32 calls the Rust compose function with 32-bit values.
func ComposeF32(second p.RayMatrix[float32], first p.RayMatrix[float32]) (p.RayMatrix[float32], error) {
	var out C.rm_paraxial_ray_matrix_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_compose_f32(&C.rm_paraxial_ray_matrix_f32{C.float(second.A), C.float(second.B), C.float(second.C), C.float(second.D)}, &C.rm_paraxial_ray_matrix_f32{C.float(first.A), C.float(first.B), C.float(first.C), C.float(first.D)}, &out, &detail)
	return rayMatrix32(out), result(code, &detail, "second first")
}

// TraceRayF32 calls the Rust trace_ray function with 32-bit values.
func TraceRayF32(m p.RayMatrix[float32], ray p.Ray[float32]) (p.Ray[float32], error) {
	var out C.rm_paraxial_ray_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_trace_ray_f32(&C.rm_paraxial_ray_matrix_f32{C.float(m.A), C.float(m.B), C.float(m.C), C.float(m.D)}, &C.rm_paraxial_ray_f32{C.float(ray.Height), C.float(ray.Slope)}, &out, &detail)
	return ray32(out), result(code, &detail, "m ray")
}

// DeterminantF32 calls the Rust determinant function with 32-bit values.
func DeterminantF32(m p.RayMatrix[float32]) (float32, error) {
	var out C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_determinant_f32(&C.rm_paraxial_ray_matrix_f32{C.float(m.A), C.float(m.B), C.float(m.C), C.float(m.D)}, &out, &detail)
	return float32(out), result(code, &detail, "m")
}

// RayleighRangeF32 calls the Rust rayleigh_range function with 32-bit values.
func RayleighRangeF32(waistRadius float32, wavelength float32, index float32) (float32, error) {
	var out C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_rayleigh_range_f32(C.float(waistRadius), C.float(wavelength), C.float(index), &out, &detail)
	return float32(out), result(code, &detail, "waist_radius wavelength index")
}

// BeamRadiusF32 calls the Rust beam_radius function with 32-bit values.
func BeamRadiusF32(waistRadius float32, rayleighRange float32, z float32) (float32, error) {
	var out C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_beam_radius_f32(C.float(waistRadius), C.float(rayleighRange), C.float(z), &out, &detail)
	return float32(out), result(code, &detail, "waist_radius rayleigh_range z")
}

// WavefrontCurvatureF32 calls the Rust wavefront_curvature function with 32-bit values.
func WavefrontCurvatureF32(rayleighRange float32, z float32) (float32, error) {
	var out C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_wavefront_curvature_f32(C.float(rayleighRange), C.float(z), &out, &detail)
	return float32(out), result(code, &detail, "rayleigh_range z")
}

// GouyPhaseF32 calls the Rust gouy_phase function with 32-bit values.
func GouyPhaseF32(rayleighRange float32, z float32) (float32, error) {
	var out C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_gouy_phase_f32(C.float(rayleighRange), C.float(z), &out, &detail)
	return float32(out), result(code, &detail, "rayleigh_range z")
}

// DivergenceHalfAngleF32 calls the Rust divergence_half_angle function with 32-bit values.
func DivergenceHalfAngleF32(waistRadius float32, wavelength float32, index float32) (float32, error) {
	var out C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_divergence_half_angle_f32(C.float(waistRadius), C.float(wavelength), C.float(index), &out, &detail)
	return float32(out), result(code, &detail, "waist_radius wavelength index")
}

// WaistFromBeamF32 calls the Rust waist_from_beam function with 32-bit values.
func WaistFromBeamF32(beamRadius float32, curvature float32, wavelength float32, index float32) (p.Waist[float32], error) {
	var out C.rm_paraxial_waist_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_waist_from_beam_f32(C.float(beamRadius), C.float(curvature), C.float(wavelength), C.float(index), &out, &detail)
	return waist32(out), result(code, &detail, "beam_radius curvature wavelength index")
}

// TransformQF32 calls the Rust transform_q function with 32-bit values.
func TransformQF32(m p.RayMatrix[float32], q p.Complex[float32]) (p.Complex[float32], error) {
	var out C.rm_paraxial_complex_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_transform_q_f32(&C.rm_paraxial_ray_matrix_f32{C.float(m.A), C.float(m.B), C.float(m.C), C.float(m.D)}, &C.rm_paraxial_complex_f32{C.float(q.Re), C.float(q.Im)}, &out, &detail)
	return complex32(out), result(code, &detail, "m q")
}

// WaistAfterSystemF32 calls the Rust waist_after_system function with 32-bit values.
func WaistAfterSystemF32(m p.RayMatrix[float32], waist p.Waist[float32], wavelength float32, indexIn float32, indexOut float32) (p.Waist[float32], error) {
	var out C.rm_paraxial_waist_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_waist_after_system_f32(&C.rm_paraxial_ray_matrix_f32{C.float(m.A), C.float(m.B), C.float(m.C), C.float(m.D)}, &C.rm_paraxial_waist_f32{C.float(waist.Radius), C.float(waist.Position)}, C.float(wavelength), C.float(indexIn), C.float(indexOut), &out, &detail)
	return waist32(out), result(code, &detail, "m waist wavelength index_in index_out")
}

// GParameterF32 calls the Rust g_parameter function with 32-bit values.
func GParameterF32(length float32, curvature float32) (float32, error) {
	var out C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_g_parameter_f32(C.float(length), C.float(curvature), &out, &detail)
	return float32(out), result(code, &detail, "length curvature")
}

// CavityWaistF32 calls the Rust cavity_waist function with 32-bit values.
func CavityWaistF32(length float32, curvature1 float32, curvature2 float32, wavelength float32) (p.Waist[float32], error) {
	var out C.rm_paraxial_waist_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_cavity_waist_f32(C.float(length), C.float(curvature1), C.float(curvature2), C.float(wavelength), &out, &detail)
	return waist32(out), result(code, &detail, "length curvature_1 curvature_2 wavelength")
}

// GouyPhaseOnePassF32 calls the Rust gouy_phase_one_pass function with 32-bit values.
func GouyPhaseOnePassF32(length float32, curvature1 float32, curvature2 float32) (float32, error) {
	var out C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_gouy_phase_one_pass_f32(C.float(length), C.float(curvature1), C.float(curvature2), &out, &detail)
	return float32(out), result(code, &detail, "length curvature_1 curvature_2")
}

// ThickLensMatrixF32 calls the Rust thick_lens_matrix function with 32-bit values.
func ThickLensMatrixF32(curvature1 float32, curvature2 float32, thickness float32, lensIndex float32, mediumIndex float32) (p.RayMatrix[float32], error) {
	var out C.rm_paraxial_ray_matrix_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_thick_lens_matrix_f32(C.float(curvature1), C.float(curvature2), C.float(thickness), C.float(lensIndex), C.float(mediumIndex), &out, &detail)
	return rayMatrix32(out), result(code, &detail, "curvature_1 curvature_2 thickness lens_index medium_index")
}

// ThickLensFocalLengthF32 calls the Rust thick_lens_focal_length function with 32-bit values.
func ThickLensFocalLengthF32(curvature1 float32, curvature2 float32, thickness float32, lensIndex float32, mediumIndex float32) (float32, error) {
	var out C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_thick_lens_focal_length_f32(C.float(curvature1), C.float(curvature2), C.float(thickness), C.float(lensIndex), C.float(mediumIndex), &out, &detail)
	return float32(out), result(code, &detail, "curvature_1 curvature_2 thickness lens_index medium_index")
}

// ThinLensImageF32 calls the Rust thin_lens_image function with 32-bit values.
func ThinLensImageF32(focalLength float32, objectDistance float32) (p.Image[float32], error) {
	var out C.rm_paraxial_image_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_thin_lens_image_f32(C.float(focalLength), C.float(objectDistance), &out, &detail)
	return image32(out), result(code, &detail, "focal_length object_distance")
}

// NewCardinalPointsF32 calls the Rust cardinal_points function with 32-bit values.
func NewCardinalPointsF32(m p.RayMatrix[float32], indexIn float32, indexOut float32) (p.CardinalPoints[float32], error) {
	var out C.rm_paraxial_cardinal_points_result_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_cardinal_points_f32(&C.rm_paraxial_ray_matrix_f32{C.float(m.A), C.float(m.B), C.float(m.C), C.float(m.D)}, C.float(indexIn), C.float(indexOut), &out, &detail)
	return cardinalPointsResult32(out), result(code, &detail, "m index_in index_out")
}

// SurfaceSeidelF32 calls the Rust surface_seidel function with 32-bit values.
func SurfaceSeidelF32(curvature float32, indexBefore float32, indexAfter float32, marginal p.Ray[float32], chief p.Ray[float32]) (p.SeidelSums[float32], error) {
	var out C.rm_paraxial_seidel_sums_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_surface_seidel_f32(C.float(curvature), C.float(indexBefore), C.float(indexAfter), &C.rm_paraxial_ray_f32{C.float(marginal.Height), C.float(marginal.Slope)}, &C.rm_paraxial_ray_f32{C.float(chief.Height), C.float(chief.Slope)}, &out, &detail)
	return seidelSums32(out), result(code, &detail, "curvature index_before index_after marginal chief")
}

// MirrorSpotRadiiF32 calls the Rust mirror_spot_radii function with 32-bit values.
func MirrorSpotRadiiF32(length float32, curvature1 float32, curvature2 float32, wavelength float32) (float32, float32, error) {
	var out_mirror_1 C.float
	var out_mirror_2 C.float
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_mirror_spot_radii_f32(C.float(length), C.float(curvature1), C.float(curvature2), C.float(wavelength), &out_mirror_1, &out_mirror_2, &detail)
	return float32(out_mirror_1), float32(out_mirror_2), result(code, &detail, "length curvature_1 curvature_2 wavelength")
}

// SystemMatrixF32 calls the Rust system_matrix function with 32-bit values.
func SystemMatrixF32(elements []p.RayMatrix[float32]) (p.RayMatrix[float32], error) {
	var cElements [C.RM_PARAXIAL_MAX_ELEMENTS]C.rm_paraxial_ray_matrix_f32
	for i, v := range elements[:min(len(elements), len(cElements))] {
		cElements[i] = C.rm_paraxial_ray_matrix_f32{C.float(v.A), C.float(v.B), C.float(v.C), C.float(v.D)}
	}
	var out C.rm_paraxial_ray_matrix_f32
	var detail C.rm_paraxial_error_detail
	code := C.rm_paraxial_system_matrix_f32(&cElements[0], C.size_t(len(elements)), &out, &detail)
	return rayMatrix32(out), result(code, &detail, "elements elements_len")
}

// ErrorKind decodes the low byte of a C status code.
func ErrorKind(code int32) int32 { return int32(C.rm_paraxial_error_kind(C.int32_t(code))) }

// ErrorKindName returns the static C status name as a Go string.
func ErrorKindName(code int32) string {
	return C.GoString(C.rm_paraxial_error_kind_name(C.int32_t(code)))
}

// Version returns the version of the linked Rust library.
func Version() string { return C.GoString(C.rm_paraxial_version()) }
