// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathParaxial

/// The functions on numbers without a standard deviation.
public enum Paraxial {
    /// matrix: lengths share units; inverse length curvature; radians.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func propagation(distance: Double) throws -> RayMatrix {
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_propagation(distance, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_propagation_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func propagation(distance: Float) throws -> RayMatrixF32 {
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_propagation_f32(distance, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }

    /// Calls `rm_paraxial_thin_lens`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLens(focalLength: Double) throws -> RayMatrix {
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens(focalLength, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_thin_lens_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLens(focalLength: Float) throws -> RayMatrixF32 {
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_f32(focalLength, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }

    /// Calls `rm_paraxial_curved_mirror`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedMirror(curvature: Double) throws -> RayMatrix {
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_curved_mirror(curvature, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_curved_mirror_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedMirror(curvature: Float) throws -> RayMatrixF32 {
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_curved_mirror_f32(curvature, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }

    /// Calls `rm_paraxial_curved_interface`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedInterface(curvature: Double, indexBefore: Double, indexAfter: Double) throws -> RayMatrix {
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_curved_interface(curvature, indexBefore, indexAfter, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_curved_interface_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedInterface(curvature: Float, indexBefore: Float, indexAfter: Float) throws -> RayMatrixF32 {
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_curved_interface_f32(curvature, indexBefore, indexAfter, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }

    /// Calls `rm_paraxial_compose`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func compose(second: RayMatrix, first: RayMatrix) throws -> RayMatrix {
        var secondC = second.cValue
        var firstC = first.cValue
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_compose(&secondC, &firstC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_compose_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func compose(second: RayMatrixF32, first: RayMatrixF32) throws -> RayMatrixF32 {
        var secondC = second.cValue
        var firstC = first.cValue
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_compose_f32(&secondC, &firstC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }

    /// Calls `rm_paraxial_trace_ray`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func traceRay(m: RayMatrix, ray: Ray) throws -> Ray {
        var mC = m.cValue
        var rayC = ray.cValue
        var oOut = rm_paraxial_ray()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_trace_ray(&mC, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Ray(oOut)
    }

    /// Calls `rm_paraxial_trace_ray_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func traceRay(m: RayMatrixF32, ray: RayF32) throws -> RayF32 {
        var mC = m.cValue
        var rayC = ray.cValue
        var oOut = rm_paraxial_ray_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_trace_ray_f32(&mC, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayF32(oOut)
    }

    /// Calls `rm_paraxial_determinant`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func determinant(m: RayMatrix) throws -> Double {
        var mC = m.cValue
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_determinant(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_determinant_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func determinant(m: RayMatrixF32) throws -> Float {
        var mC = m.cValue
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_determinant_f32(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// gaussian: lengths share units; inverse length curvature; radians.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRange(waistRadius: Double, wavelength: Double, index: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_rayleigh_range(waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_rayleigh_range_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRange(waistRadius: Float, wavelength: Float, index: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_rayleigh_range_f32(waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_beam_radius`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func beamRadius(waistRadius: Double, rayleighRange: Double, z: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_beam_radius(waistRadius, rayleighRange, z, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_beam_radius_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func beamRadius(waistRadius: Float, rayleighRange: Float, z: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_beam_radius_f32(waistRadius, rayleighRange, z, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_wavefront_curvature`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func wavefrontCurvature(rayleighRange: Double, z: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_wavefront_curvature(rayleighRange, z, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_wavefront_curvature_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func wavefrontCurvature(rayleighRange: Float, z: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_wavefront_curvature_f32(rayleighRange, z, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_gouy_phase`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhase(rayleighRange: Double, z: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase(rayleighRange, z, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_gouy_phase_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhase(rayleighRange: Float, z: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_f32(rayleighRange, z, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_divergence_half_angle`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngle(waistRadius: Double, wavelength: Double, index: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_divergence_half_angle(waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_divergence_half_angle_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngle(waistRadius: Float, wavelength: Float, index: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_divergence_half_angle_f32(waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_waist_from_beam`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistFromBeam(beamRadius: Double, curvature: Double, wavelength: Double, index: Double) throws -> Waist {
        var oOut = rm_paraxial_waist()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_waist_from_beam(beamRadius, curvature, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Waist(oOut)
    }

    /// Calls `rm_paraxial_waist_from_beam_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistFromBeam(beamRadius: Float, curvature: Float, wavelength: Float, index: Float) throws -> WaistF32 {
        var oOut = rm_paraxial_waist_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_waist_from_beam_f32(beamRadius, curvature, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return WaistF32(oOut)
    }

    /// beam: lengths share units; inverse length curvature; radians.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func transformQ(m: RayMatrix, q: Complex) throws -> Complex {
        var mC = m.cValue
        var qC = q.cValue
        var oOut = rm_paraxial_complex()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_transform_q(&mC, &qC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Complex(oOut)
    }

    /// Calls `rm_paraxial_transform_q_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func transformQ(m: RayMatrixF32, q: ComplexF32) throws -> ComplexF32 {
        var mC = m.cValue
        var qC = q.cValue
        var oOut = rm_paraxial_complex_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_transform_q_f32(&mC, &qC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return ComplexF32(oOut)
    }

    /// Calls `rm_paraxial_waist_after_system`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistAfterSystem(m: RayMatrix, waist: Waist, wavelength: Double, indexIn: Double, indexOut: Double) throws -> Waist {
        var mC = m.cValue
        var waistC = waist.cValue
        var oOut = rm_paraxial_waist()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_waist_after_system(&mC, &waistC, wavelength, indexIn, indexOut, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Waist(oOut)
    }

    /// Calls `rm_paraxial_waist_after_system_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistAfterSystem(m: RayMatrixF32, waist: WaistF32, wavelength: Float, indexIn: Float, indexOut: Float) throws -> WaistF32 {
        var mC = m.cValue
        var waistC = waist.cValue
        var oOut = rm_paraxial_waist_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_waist_after_system_f32(&mC, &waistC, wavelength, indexIn, indexOut, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return WaistF32(oOut)
    }

    /// cavity: lengths share units; inverse length curvature; radians.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gParameter(length: Double, curvature: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_g_parameter(length, curvature, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_g_parameter_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gParameter(length: Float, curvature: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_g_parameter_f32(length, curvature, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_cavity_waist`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cavityWaist(length: Double, curvature1: Double, curvature2: Double, wavelength: Double) throws -> Waist {
        var oOut = rm_paraxial_waist()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_cavity_waist(length, curvature1, curvature2, wavelength, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Waist(oOut)
    }

    /// Calls `rm_paraxial_cavity_waist_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cavityWaist(length: Float, curvature1: Float, curvature2: Float, wavelength: Float) throws -> WaistF32 {
        var oOut = rm_paraxial_waist_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_cavity_waist_f32(length, curvature1, curvature2, wavelength, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return WaistF32(oOut)
    }

    /// Calls `rm_paraxial_gouy_phase_one_pass`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseOnePass(length: Double, curvature1: Double, curvature2: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_one_pass(length, curvature1, curvature2, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_gouy_phase_one_pass_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseOnePass(length: Float, curvature1: Float, curvature2: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_one_pass_f32(length, curvature1, curvature2, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// lens: lengths share units; inverse length curvature; radians.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensMatrix(curvature1: Double, curvature2: Double, thickness: Double, lensIndex: Double, mediumIndex: Double) throws -> RayMatrix {
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thick_lens_matrix(curvature1, curvature2, thickness, lensIndex, mediumIndex, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_thick_lens_matrix_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensMatrix(curvature1: Float, curvature2: Float, thickness: Float, lensIndex: Float, mediumIndex: Float) throws -> RayMatrixF32 {
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thick_lens_matrix_f32(curvature1, curvature2, thickness, lensIndex, mediumIndex, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }

    /// Calls `rm_paraxial_thick_lens_focal_length`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensFocalLength(curvature1: Double, curvature2: Double, thickness: Double, lensIndex: Double, mediumIndex: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thick_lens_focal_length(curvature1, curvature2, thickness, lensIndex, mediumIndex, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_thick_lens_focal_length_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensFocalLength(curvature1: Float, curvature2: Float, thickness: Float, lensIndex: Float, mediumIndex: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thick_lens_focal_length_f32(curvature1, curvature2, thickness, lensIndex, mediumIndex, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_thin_lens_image`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensImage(focalLength: Double, objectDistance: Double) throws -> Image {
        var oOut = rm_paraxial_image()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_image(focalLength, objectDistance, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Image(oOut)
    }

    /// Calls `rm_paraxial_thin_lens_image_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensImage(focalLength: Float, objectDistance: Float) throws -> ImageF32 {
        var oOut = rm_paraxial_image_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_image_f32(focalLength, objectDistance, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return ImageF32(oOut)
    }

    /// cardinal: lengths share units; inverse length curvature; radians.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cardinalPoints(m: RayMatrix, indexIn: Double, indexOut: Double) throws -> CardinalPointsResult {
        var mC = m.cValue
        var oOut = rm_paraxial_cardinal_points_result()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_cardinal_points(&mC, indexIn, indexOut, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return CardinalPointsResult(oOut)
    }

    /// Calls `rm_paraxial_cardinal_points_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cardinalPoints(m: RayMatrixF32, indexIn: Float, indexOut: Float) throws -> CardinalPointsResultF32 {
        var mC = m.cValue
        var oOut = rm_paraxial_cardinal_points_result_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_cardinal_points_f32(&mC, indexIn, indexOut, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return CardinalPointsResultF32(oOut)
    }

    /// seidel: lengths share units; inverse length curvature; radians.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func surfaceSeidel(curvature: Double, indexBefore: Double, indexAfter: Double, marginal: Ray, chief: Ray) throws -> SeidelSums {
        var marginalC = marginal.cValue
        var chiefC = chief.cValue
        var oOut = rm_paraxial_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_surface_seidel(curvature, indexBefore, indexAfter, &marginalC, &chiefC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return SeidelSums(oOut)
    }

    /// Calls `rm_paraxial_surface_seidel_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func surfaceSeidel(curvature: Float, indexBefore: Float, indexAfter: Float, marginal: RayF32, chief: RayF32) throws -> SeidelSumsF32 {
        var marginalC = marginal.cValue
        var chiefC = chief.cValue
        var oOut = rm_paraxial_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_surface_seidel_f32(curvature, indexBefore, indexAfter, &marginalC, &chiefC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return SeidelSumsF32(oOut)
    }

    /// Calls `rm_paraxial_grin_medium`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func grinMedium(length: Double, gradient: Double) throws -> RayMatrix {
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_grin_medium(length, gradient, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_grin_medium_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func grinMedium(length: Float, gradient: Float) throws -> RayMatrixF32 {
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_grin_medium_f32(length, gradient, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }

    /// Calls `rm_paraxial_real_refract`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realRefract(curvature: Double, indexBefore: Double, indexAfter: Double, ray: Ray) throws -> Ray {
        var rayC = ray.cValue
        var oOut = rm_paraxial_ray()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_real_refract(curvature, indexBefore, indexAfter, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Ray(oOut)
    }

    /// Calls `rm_paraxial_real_refract_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realRefract(curvature: Float, indexBefore: Float, indexAfter: Float, ray: RayF32) throws -> RayF32 {
        var rayC = ray.cValue
        var oOut = rm_paraxial_ray_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_real_refract_f32(curvature, indexBefore, indexAfter, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayF32(oOut)
    }

    /// Calls `rm_paraxial_real_transfer`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realTransfer(distance: Double, ray: Ray) throws -> Ray {
        var rayC = ray.cValue
        var oOut = rm_paraxial_ray()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_real_transfer(distance, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Ray(oOut)
    }

    /// Calls `rm_paraxial_real_transfer_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realTransfer(distance: Float, ray: RayF32) throws -> RayF32 {
        var rayC = ray.cValue
        var oOut = rm_paraxial_ray_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_real_transfer_f32(distance, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayF32(oOut)
    }

    /// Calls `rm_paraxial_abbe_number`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func abbeNumber(indexD: Double, indexF: Double, indexC: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_abbe_number(indexD, indexF, indexC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_abbe_number_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func abbeNumber(indexD: Float, indexF: Float, indexC: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_abbe_number_f32(indexD, indexF, indexC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_partial_dispersion`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func partialDispersion(indexShort: Double, indexLong: Double, indexF: Double, indexC: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_partial_dispersion(indexShort, indexLong, indexF, indexC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_partial_dispersion_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func partialDispersion(indexShort: Float, indexLong: Float, indexF: Float, indexC: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_partial_dispersion_f32(indexShort, indexLong, indexF, indexC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_axial_colour`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func axialColour(focalLength: Double, abbe: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_axial_colour(focalLength, abbe, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_axial_colour_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func axialColour(focalLength: Float, abbe: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_axial_colour_f32(focalLength, abbe, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_secondary_spectrum`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func secondarySpectrum(focalLength: Double, partial1: Double, abbe1: Double, partial2: Double, abbe2: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_secondary_spectrum(focalLength, partial1, abbe1, partial2, abbe2, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_secondary_spectrum_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func secondarySpectrum(focalLength: Float, partial1: Float, abbe1: Float, partial2: Float, abbe2: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_secondary_spectrum_f32(focalLength, partial1, abbe1, partial2, abbe2, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_stop_shift_seidel`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func stopShiftSeidel(sums: SeidelSums, e: Double) throws -> SeidelSums {
        var sumsC = sums.cValue
        var oOut = rm_paraxial_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_stop_shift_seidel(&sumsC, e, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return SeidelSums(oOut)
    }

    /// Calls `rm_paraxial_stop_shift_seidel_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func stopShiftSeidel(sums: SeidelSumsF32, e: Float) throws -> SeidelSumsF32 {
        var sumsC = sums.cValue
        var oOut = rm_paraxial_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_stop_shift_seidel_f32(&sumsC, e, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return SeidelSumsF32(oOut)
    }

    /// Calls `rm_paraxial_thin_lens_seidel`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensSeidel(power: Double, lensIndex: Double, shape: Double, position: Double, height: Double, lagrange: Double) throws -> SeidelSums {
        var oOut = rm_paraxial_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_seidel(power, lensIndex, shape, position, height, lagrange, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return SeidelSums(oOut)
    }

    /// Calls `rm_paraxial_thin_lens_seidel_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensSeidel(power: Float, lensIndex: Float, shape: Float, position: Float, height: Float, lagrange: Float) throws -> SeidelSumsF32 {
        var oOut = rm_paraxial_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_seidel_f32(power, lensIndex, shape, position, height, lagrange, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return SeidelSumsF32(oOut)
    }

    /// Calls `rm_paraxial_best_form_shape`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func bestFormShape(lensIndex: Double, position: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_best_form_shape(lensIndex, position, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_best_form_shape_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func bestFormShape(lensIndex: Float, position: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_best_form_shape_f32(lensIndex, position, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_mode_overlap`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeOverlap(q1: Complex, q2: Complex) throws -> Double {
        var q1C = q1.cValue
        var q2C = q2.cValue
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mode_overlap(&q1C, &q2C, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_mode_overlap_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeOverlap(q1: ComplexF32, q2: ComplexF32) throws -> Float {
        var q1C = q1.cValue
        var q2C = q2.cValue
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mode_overlap_f32(&q1C, &q2C, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_system_image`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemImage(m: RayMatrix, objectDistance: Double) throws -> Image {
        var mC = m.cValue
        var oOut = rm_paraxial_image()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_system_image(&mC, objectDistance, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Image(oOut)
    }

    /// Calls `rm_paraxial_system_image_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemImage(m: RayMatrixF32, objectDistance: Float) throws -> ImageF32 {
        var mC = m.cValue
        var oOut = rm_paraxial_image_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_system_image_f32(&mC, objectDistance, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return ImageF32(oOut)
    }

    /// Calls `rm_paraxial_matrix_from_cardinal`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixFromCardinal(power: Double, frontPrincipalPoint: Double, backPrincipalPoint: Double, indexIn: Double, indexOut: Double) throws -> RayMatrix {
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_matrix_from_cardinal(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_matrix_from_cardinal_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixFromCardinal(power: Float, frontPrincipalPoint: Float, backPrincipalPoint: Float, indexIn: Float, indexOut: Float) throws -> RayMatrixF32 {
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_matrix_from_cardinal_f32(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }

    /// Calls `rm_paraxial_round_trip_stability`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripStability(m: RayMatrix) throws -> Double {
        var mC = m.cValue
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_stability(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_round_trip_stability_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripStability(m: RayMatrixF32) throws -> Float {
        var mC = m.cValue
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_stability_f32(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_round_trip_q`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripQ(m: RayMatrix) throws -> Complex {
        var mC = m.cValue
        var oOut = rm_paraxial_complex()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_q(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Complex(oOut)
    }

    /// Calls `rm_paraxial_round_trip_q_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripQ(m: RayMatrixF32) throws -> ComplexF32 {
        var mC = m.cValue
        var oOut = rm_paraxial_complex_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_q_f32(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return ComplexF32(oOut)
    }

    /// Calls `rm_paraxial_round_trip_gouy`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripGouy(m: RayMatrix) throws -> Double {
        var mC = m.cValue
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_gouy(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_round_trip_gouy_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripGouy(m: RayMatrixF32) throws -> Float {
        var mC = m.cValue
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_gouy_f32(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_rayleigh_range_m2`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangeM2(waistRadius: Double, wavelength: Double, index: Double, m2: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_rayleigh_range_m2(waistRadius, wavelength, index, m2, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_rayleigh_range_m2_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangeM2(waistRadius: Float, wavelength: Float, index: Float, m2: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_rayleigh_range_m2_f32(waistRadius, wavelength, index, m2, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_divergence_half_angle_m2`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngleM2(waistRadius: Double, wavelength: Double, index: Double, m2: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_divergence_half_angle_m2(waistRadius, wavelength, index, m2, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_divergence_half_angle_m2_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngleM2(waistRadius: Float, wavelength: Float, index: Float, m2: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_divergence_half_angle_m2_f32(waistRadius, wavelength, index, m2, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_gouy_phase_hermite_gauss`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseHermiteGauss(rayleighRange: Double, z: Double, m: UInt32, n: UInt32) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_hermite_gauss(rayleighRange, z, m, n, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_gouy_phase_hermite_gauss_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseHermiteGauss(rayleighRange: Float, z: Float, m: UInt32, n: UInt32) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_hermite_gauss_f32(rayleighRange, z, m, n, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_gouy_phase_laguerre_gauss`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseLaguerreGauss(rayleighRange: Double, z: Double, p: UInt32, l: Int32) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_laguerre_gauss(rayleighRange, z, p, l, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_gouy_phase_laguerre_gauss_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseLaguerreGauss(rayleighRange: Float, z: Float, p: UInt32, l: Int32) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_laguerre_gauss_f32(rayleighRange, z, p, l, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_matrix_power`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixPower(m: RayMatrix, n: UInt32) throws -> RayMatrix {
        var mC = m.cValue
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_matrix_power(&mC, n, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_matrix_power_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixPower(m: RayMatrixF32, n: UInt32) throws -> RayMatrixF32 {
        var mC = m.cValue
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_matrix_power_f32(&mC, n, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }

    /// modes: lengths share units; inverse length curvature; radians.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func hermiteGaussAmplitude(l: UInt32, m: UInt32, x: Double, y: Double, z: Double, waistRadius: Double, wavelength: Double, index: Double) throws -> Complex {
        var oOut = rm_paraxial_complex()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_hermite_gauss_amplitude(l, m, x, y, z, waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Complex(oOut)
    }

    /// Calls `rm_paraxial_hermite_gauss_amplitude_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func hermiteGaussAmplitude(l: UInt32, m: UInt32, x: Float, y: Float, z: Float, waistRadius: Float, wavelength: Float, index: Float) throws -> ComplexF32 {
        var oOut = rm_paraxial_complex_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_hermite_gauss_amplitude_f32(l, m, x, y, z, waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return ComplexF32(oOut)
    }

    /// Calls `rm_paraxial_hermite_gauss_intensity`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func hermiteGaussIntensity(l: UInt32, m: UInt32, x: Double, y: Double, z: Double, waistRadius: Double, wavelength: Double, index: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_hermite_gauss_intensity(l, m, x, y, z, waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_hermite_gauss_intensity_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func hermiteGaussIntensity(l: UInt32, m: UInt32, x: Float, y: Float, z: Float, waistRadius: Float, wavelength: Float, index: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_hermite_gauss_intensity_f32(l, m, x, y, z, waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_laguerre_gauss_amplitude`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func laguerreGaussAmplitude(p: UInt32, l: Int32, r: Double, phi: Double, z: Double, waistRadius: Double, wavelength: Double, index: Double) throws -> Complex {
        var oOut = rm_paraxial_complex()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_laguerre_gauss_amplitude(p, l, r, phi, z, waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Complex(oOut)
    }

    /// Calls `rm_paraxial_laguerre_gauss_amplitude_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func laguerreGaussAmplitude(p: UInt32, l: Int32, r: Float, phi: Float, z: Float, waistRadius: Float, wavelength: Float, index: Float) throws -> ComplexF32 {
        var oOut = rm_paraxial_complex_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_laguerre_gauss_amplitude_f32(p, l, r, phi, z, waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return ComplexF32(oOut)
    }

    /// Calls `rm_paraxial_laguerre_gauss_intensity`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func laguerreGaussIntensity(p: UInt32, l: Int32, r: Double, phi: Double, z: Double, waistRadius: Double, wavelength: Double, index: Double) throws -> Double {
        var oOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_laguerre_gauss_intensity(p, l, r, phi, z, waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_laguerre_gauss_intensity_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func laguerreGaussIntensity(p: UInt32, l: Int32, r: Float, phi: Float, z: Float, waistRadius: Float, wavelength: Float, index: Float) throws -> Float {
        var oOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_laguerre_gauss_intensity_f32(p, l, r, phi, z, waistRadius, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return oOut
    }

    /// Calls `rm_paraxial_elliptical_gauss_amplitude`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func ellipticalGaussAmplitude(x: Double, y: Double, z: Double, waistX: Double, waistY: Double, z0X: Double, z0Y: Double, wavelength: Double, index: Double) throws -> Complex {
        var oOut = rm_paraxial_complex()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_elliptical_gauss_amplitude(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return Complex(oOut)
    }

    /// Calls `rm_paraxial_elliptical_gauss_amplitude_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func ellipticalGaussAmplitude(x: Float, y: Float, z: Float, waistX: Float, waistY: Float, z0X: Float, z0Y: Float, wavelength: Float, index: Float) throws -> ComplexF32 {
        var oOut = rm_paraxial_complex_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_elliptical_gauss_amplitude_f32(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return ComplexF32(oOut)
    }

    /// Calls `rm_paraxial_mirror_spot_radii`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func mirrorSpotRadii(length: Double, curvature1: Double, curvature2: Double, wavelength: Double) throws -> (mirror1: Double, mirror2: Double) {
        var oOutMirror1: Double = 0
        var oOutMirror2: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mirror_spot_radii(length, curvature1, curvature2, wavelength, &oOutMirror1, &oOutMirror2, &detail)
        try raiseIfFailed(code, detail)
        return (mirror1: oOutMirror1, mirror2: oOutMirror2)
    }

    /// Calls `rm_paraxial_mirror_spot_radii_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func mirrorSpotRadii(length: Float, curvature1: Float, curvature2: Float, wavelength: Float) throws -> (mirror1: Float, mirror2: Float) {
        var oOutMirror1: Float = 0
        var oOutMirror2: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mirror_spot_radii_f32(length, curvature1, curvature2, wavelength, &oOutMirror1, &oOutMirror2, &detail)
        try raiseIfFailed(code, detail)
        return (mirror1: oOutMirror1, mirror2: oOutMirror2)
    }

    /// Calls `rm_paraxial_mode_matching_distances`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeMatchingDistances(waistIn: Double, waistOut: Double, focalLength: Double, wavelength: Double, index: Double) throws -> (distanceIn: Double, distanceOut: Double) {
        var oOutDistanceIn: Double = 0
        var oOutDistanceOut: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mode_matching_distances(waistIn, waistOut, focalLength, wavelength, index, &oOutDistanceIn, &oOutDistanceOut, &detail)
        try raiseIfFailed(code, detail)
        return (distanceIn: oOutDistanceIn, distanceOut: oOutDistanceOut)
    }

    /// Calls `rm_paraxial_mode_matching_distances_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeMatchingDistances(waistIn: Float, waistOut: Float, focalLength: Float, wavelength: Float, index: Float) throws -> (distanceIn: Float, distanceOut: Float) {
        var oOutDistanceIn: Float = 0
        var oOutDistanceOut: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mode_matching_distances_f32(waistIn, waistOut, focalLength, wavelength, index, &oOutDistanceIn, &oOutDistanceOut, &detail)
        try raiseIfFailed(code, detail)
        return (distanceIn: oOutDistanceIn, distanceOut: oOutDistanceOut)
    }

    /// Calls `rm_paraxial_achromat_powers`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func achromatPowers(power: Double, abbe1: Double, abbe2: Double) throws -> (power1: Double, power2: Double) {
        var oOutPower1: Double = 0
        var oOutPower2: Double = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_achromat_powers(power, abbe1, abbe2, &oOutPower1, &oOutPower2, &detail)
        try raiseIfFailed(code, detail)
        return (power1: oOutPower1, power2: oOutPower2)
    }

    /// Calls `rm_paraxial_achromat_powers_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func achromatPowers(power: Float, abbe1: Float, abbe2: Float) throws -> (power1: Float, power2: Float) {
        var oOutPower1: Float = 0
        var oOutPower2: Float = 0
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_achromat_powers_f32(power, abbe1, abbe2, &oOutPower1, &oOutPower2, &detail)
        try raiseIfFailed(code, detail)
        return (power1: oOutPower1, power2: oOutPower2)
    }

    /// Calls `rm_paraxial_system_seidel`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemSeidel(curvatures: [Double], indices: [Double], gaps: [Double], marginal: Ray, chief: Ray) throws -> SeidelSums {
        var marginalC = marginal.cValue
        var chiefC = chief.cValue
        var oOut = rm_paraxial_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = curvatures.withUnsafeBufferPointer { curvaturesP in indices.withUnsafeBufferPointer { indicesP in gaps.withUnsafeBufferPointer { gapsP in rm_paraxial_system_seidel(curvaturesP.baseAddress, curvatures.count, indicesP.baseAddress, indices.count, gapsP.baseAddress, gaps.count, &marginalC, &chiefC, &oOut, &detail) } } }
        try raiseIfFailed(code, detail)
        return SeidelSums(oOut)
    }

    /// Calls `rm_paraxial_system_seidel_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemSeidel(curvatures: [Float], indices: [Float], gaps: [Float], marginal: RayF32, chief: RayF32) throws -> SeidelSumsF32 {
        var marginalC = marginal.cValue
        var chiefC = chief.cValue
        var oOut = rm_paraxial_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = curvatures.withUnsafeBufferPointer { curvaturesP in indices.withUnsafeBufferPointer { indicesP in gaps.withUnsafeBufferPointer { gapsP in rm_paraxial_system_seidel_f32(curvaturesP.baseAddress, curvatures.count, indicesP.baseAddress, indices.count, gapsP.baseAddress, gaps.count, &marginalC, &chiefC, &oOut, &detail) } } }
        try raiseIfFailed(code, detail)
        return SeidelSumsF32(oOut)
    }

    /// Calls `rm_paraxial_system_matrix`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemMatrix(elements: [RayMatrix]) throws -> RayMatrix {
        let elementsC = elements.map { $0.cValue }
        var oOut = rm_paraxial_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = elementsC.withUnsafeBufferPointer { elementsP in rm_paraxial_system_matrix(elementsP.baseAddress, elements.count, &oOut, &detail) }
        try raiseIfFailed(code, detail)
        return RayMatrix(oOut)
    }

    /// Calls `rm_paraxial_system_matrix_f32`.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemMatrix(elements: [RayMatrixF32]) throws -> RayMatrixF32 {
        let elementsC = elements.map { $0.cValue }
        var oOut = rm_paraxial_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = elementsC.withUnsafeBufferPointer { elementsP in rm_paraxial_system_matrix_f32(elementsP.baseAddress, elements.count, &oOut, &detail) }
        try raiseIfFailed(code, detail)
        return RayMatrixF32(oOut)
    }
}
