// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathParaxial

/// The functions on numbers with a standard deviation.
public enum ParaxialUncertain {
    /// Free propagation matrix with measured distance.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func propagationUncertain(distance: Measured) throws -> MeasuredOutRayMatrix {
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_propagation_u(distance.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrix(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func propagationPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRayMatrix, Double> {
        guard values.count == 1, stdDev.count == 1, corr == nil || corr?.count == 1 else {
        throw badInput("values", "needs 1 values, 1 standard deviations and a 1 by 1 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_propagation_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrix(oOut), gradient: gradient)
    }

    /// Thin lens matrix with measured focal length.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensUncertain(focalLength: Measured) throws -> MeasuredOutRayMatrix {
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_u(focalLength.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrix(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRayMatrix, Double> {
        guard values.count == 1, stdDev.count == 1, corr == nil || corr?.count == 1 else {
        throw badInput("values", "needs 1 values, 1 standard deviations and a 1 by 1 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thin_lens_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrix(oOut), gradient: gradient)
    }

    /// Curved mirror matrix with measured curvature.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedMirrorUncertain(curvature: Measured) throws -> MeasuredOutRayMatrix {
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_curved_mirror_u(curvature.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrix(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedMirrorPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRayMatrix, Double> {
        guard values.count == 1, stdDev.count == 1, corr == nil || corr?.count == 1 else {
        throw badInput("values", "needs 1 values, 1 standard deviations and a 1 by 1 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_curved_mirror_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrix(oOut), gradient: gradient)
    }

    /// Refracting interface matrix with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedInterfaceUncertain(curvature: Measured, indexBefore: Measured, indexAfter: Measured) throws -> MeasuredOutRayMatrix {
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_curved_interface_u(curvature.cValue, indexBefore.cValue, indexAfter.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrix(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedInterfacePropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRayMatrix, Double> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 12)
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_curved_interface_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrix(oOut), gradient: gradient)
    }

    /// Graded-index medium matrix with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func grinMediumUncertain(length: Measured, gradient: Measured) throws -> MeasuredOutRayMatrix {
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_grin_medium_u(length.cValue, gradient.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrix(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func grinMediumPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRayMatrix, Double> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 8)
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_grin_medium_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrix(oOut), gradient: gradient)
    }

    /// Real ray after a straight path, measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realTransferUncertain(distance: Measured, ray: MeasuredRay) throws -> MeasuredOutRay {
        var rayC = ray.cValue
        var oOut = rm_paraxial_measured_out_ray()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_real_transfer_u(distance.cValue, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRay(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realTransferPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRay, Double> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 6)
        var oOut = rm_paraxial_measured_out_ray()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_real_transfer_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRay(oOut), gradient: gradient)
    }

    /// Refracted real ray, measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realRefractUncertain(curvature: Measured, indexBefore: Measured, indexAfter: Measured, ray: MeasuredRay) throws -> MeasuredOutRay {
        var rayC = ray.cValue
        var oOut = rm_paraxial_measured_out_ray()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_real_refract_u(curvature.cValue, indexBefore.cValue, indexAfter.cValue, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRay(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realRefractPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRay, Double> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 10)
        var oOut = rm_paraxial_measured_out_ray()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_real_refract_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRay(oOut), gradient: gradient)
    }

    /// Rayleigh range with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangeUncertain(waistRadius: Measured, wavelength: Measured, index: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_rayleigh_range_u(waistRadius.cValue, wavelength.cValue, index.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangePropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 3)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_rayleigh_range_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Beam radius with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func beamRadiusUncertain(waistRadius: Measured, rayleighRange: Measured, z: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_beam_radius_u(waistRadius.cValue, rayleighRange.cValue, z.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func beamRadiusPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 3)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_beam_radius_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Wavefront curvature with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func wavefrontCurvatureUncertain(rayleighRange: Measured, z: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_wavefront_curvature_u(rayleighRange.cValue, z.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func wavefrontCurvaturePropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 2)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_wavefront_curvature_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Gouy phase with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseUncertain(rayleighRange: Measured, z: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_u(rayleighRange.cValue, z.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhasePropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 2)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_gouy_phase_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Divergence half-angle with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngleUncertain(waistRadius: Measured, wavelength: Measured, index: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_divergence_half_angle_u(waistRadius.cValue, wavelength.cValue, index.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAnglePropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 3)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_divergence_half_angle_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Waist from beam radius and curvature, measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistFromBeamUncertain(beamRadius: Measured, curvature: Measured, wavelength: Measured, index: Measured) throws -> MeasuredOutWaist {
        var oOut = rm_paraxial_measured_out_waist()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_waist_from_beam_u(beamRadius.cValue, curvature.cValue, wavelength.cValue, index.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutWaist(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistFromBeamPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutWaist, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 8)
        var oOut = rm_paraxial_measured_out_waist()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_waist_from_beam_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutWaist(oOut), gradient: gradient)
    }

    /// M-squared Rayleigh range with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangeM2Uncertain(waistRadius: Measured, wavelength: Measured, index: Measured, m2: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_rayleigh_range_m2_u(waistRadius.cValue, wavelength.cValue, index.cValue, m2.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangeM2Propagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_rayleigh_range_m2_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// M-squared divergence half-angle with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngleM2Uncertain(waistRadius: Measured, wavelength: Measured, index: Measured, m2: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_divergence_half_angle_m2_u(waistRadius.cValue, wavelength.cValue, index.cValue, m2.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngleM2Propagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_divergence_half_angle_m2_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Hermite-Gauss Gouy phase with measured inputs; orders are exact.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseHermiteGaussUncertain(rayleighRange: Measured, z: Measured, m: UInt32, n: UInt32) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_hermite_gauss_u(rayleighRange.cValue, z.cValue, m, n, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseHermiteGaussPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil, m: UInt32, n: UInt32) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 2)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_gouy_phase_hermite_gauss_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, m, n, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Laguerre-Gauss Gouy phase with measured inputs; orders are exact.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseLaguerreGaussUncertain(rayleighRange: Measured, z: Measured, p: UInt32, l: Int32) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_laguerre_gauss_u(rayleighRange.cValue, z.cValue, p, l, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseLaguerreGaussPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil, p: UInt32, l: Int32) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 2)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_gouy_phase_laguerre_gauss_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, p, l, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Output waist with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistAfterSystemUncertain(m: MeasuredRayMatrix, waist: MeasuredWaist, wavelength: Measured, indexIn: Measured, indexOut: Measured) throws -> MeasuredOutWaist {
        var mC = m.cValue
        var waistC = waist.cValue
        var oOut = rm_paraxial_measured_out_waist()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_waist_after_system_u(&mC, &waistC, wavelength.cValue, indexIn.cValue, indexOut.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutWaist(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistAfterSystemPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutWaist, Double> {
        guard values.count == 9, stdDev.count == 9, corr == nil || corr?.count == 81 else {
        throw badInput("values", "needs 9 values, 9 standard deviations and a 9 by 9 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 18)
        var oOut = rm_paraxial_measured_out_waist()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_waist_after_system_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutWaist(oOut), gradient: gradient)
    }

    /// Mode matching distances with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeMatchingDistancesUncertain(waistIn: Measured, waistOut: Measured, focalLength: Measured, wavelength: Measured, index: Measured) throws -> (distanceIn: MeasuredOut, distanceOut: MeasuredOut) {
        var oOutDistanceIn = rm_measured_out()
        var oOutDistanceOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mode_matching_distances_u(waistIn.cValue, waistOut.cValue, focalLength.cValue, wavelength.cValue, index.cValue, &oOutDistanceIn, &oOutDistanceOut, &detail)
        try raiseIfFailed(code, detail)
        return (distanceIn: MeasuredOut(oOutDistanceIn), distanceOut: MeasuredOut(oOutDistanceOut))
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeMatchingDistancesPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<(distanceIn: MeasuredOut, distanceOut: MeasuredOut), Double> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 10)
        var oOutDistanceIn = rm_measured_out()
        var oOutDistanceOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_mode_matching_distances_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOutDistanceIn, &oOutDistanceOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: (distanceIn: MeasuredOut(oOutDistanceIn), distanceOut: MeasuredOut(oOutDistanceOut)), gradient: gradient)
    }

    /// System image with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemImageUncertain(m: MeasuredRayMatrix, objectDistance: Measured) throws -> MeasuredOutImage {
        var mC = m.cValue
        var oOut = rm_paraxial_measured_out_image()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_system_image_u(&mC, objectDistance.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutImage(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemImagePropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutImage, Double> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 10)
        var oOut = rm_paraxial_measured_out_image()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_system_image_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutImage(oOut), gradient: gradient)
    }

    /// Cardinal points with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cardinalPointsUncertain(m: MeasuredRayMatrix, indexIn: Measured, indexOut: Measured) throws -> MeasuredOutCardinalPoints {
        var mC = m.cValue
        var oOut = rm_paraxial_measured_out_cardinal_points()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_cardinal_points_u(&mC, indexIn.cValue, indexOut.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutCardinalPoints(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cardinalPointsPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutCardinalPoints, Double> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 42)
        var oOut = rm_paraxial_measured_out_cardinal_points()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_cardinal_points_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutCardinalPoints(oOut), gradient: gradient)
    }

    /// Matrix from cardinal points with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixFromCardinalUncertain(power: Measured, frontPrincipalPoint: Measured, backPrincipalPoint: Measured, indexIn: Measured, indexOut: Measured) throws -> MeasuredOutRayMatrix {
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_matrix_from_cardinal_u(power.cValue, frontPrincipalPoint.cValue, backPrincipalPoint.cValue, indexIn.cValue, indexOut.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrix(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixFromCardinalPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRayMatrix, Double> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 20)
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_matrix_from_cardinal_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrix(oOut), gradient: gradient)
    }

    /// Cavity g parameter with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gParameterUncertain(length: Measured, curvature: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_g_parameter_u(length.cValue, curvature.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gParameterPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 2)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_g_parameter_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// One-pass cavity Gouy phase with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseOnePassUncertain(length: Measured, curvature1: Measured, curvature2: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_one_pass_u(length.cValue, curvature1.cValue, curvature2.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseOnePassPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 3)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_gouy_phase_one_pass_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Cavity waist with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cavityWaistUncertain(length: Measured, curvature1: Measured, curvature2: Measured, wavelength: Measured) throws -> MeasuredOutWaist {
        var oOut = rm_paraxial_measured_out_waist()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_cavity_waist_u(length.cValue, curvature1.cValue, curvature2.cValue, wavelength.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutWaist(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cavityWaistPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutWaist, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 8)
        var oOut = rm_paraxial_measured_out_waist()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_cavity_waist_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutWaist(oOut), gradient: gradient)
    }

    /// Mirror spot radii with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func mirrorSpotRadiiUncertain(length: Measured, curvature1: Measured, curvature2: Measured, wavelength: Measured) throws -> (mirror1: MeasuredOut, mirror2: MeasuredOut) {
        var oOutMirror1 = rm_measured_out()
        var oOutMirror2 = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mirror_spot_radii_u(length.cValue, curvature1.cValue, curvature2.cValue, wavelength.cValue, &oOutMirror1, &oOutMirror2, &detail)
        try raiseIfFailed(code, detail)
        return (mirror1: MeasuredOut(oOutMirror1), mirror2: MeasuredOut(oOutMirror2))
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func mirrorSpotRadiiPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<(mirror1: MeasuredOut, mirror2: MeasuredOut), Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 8)
        var oOutMirror1 = rm_measured_out()
        var oOutMirror2 = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_mirror_spot_radii_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOutMirror1, &oOutMirror2, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: (mirror1: MeasuredOut(oOutMirror1), mirror2: MeasuredOut(oOutMirror2)), gradient: gradient)
    }

    /// Thick lens matrix with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensMatrixUncertain(curvature1: Measured, curvature2: Measured, thickness: Measured, lensIndex: Measured, mediumIndex: Measured) throws -> MeasuredOutRayMatrix {
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thick_lens_matrix_u(curvature1.cValue, curvature2.cValue, thickness.cValue, lensIndex.cValue, mediumIndex.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrix(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensMatrixPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRayMatrix, Double> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 20)
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thick_lens_matrix_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrix(oOut), gradient: gradient)
    }

    /// Thick lens focal length with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensFocalLengthUncertain(curvature1: Measured, curvature2: Measured, thickness: Measured, lensIndex: Measured, mediumIndex: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thick_lens_focal_length_u(curvature1.cValue, curvature2.cValue, thickness.cValue, lensIndex.cValue, mediumIndex.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensFocalLengthPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 5)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thick_lens_focal_length_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Thin lens image with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensImageUncertain(focalLength: Measured, objectDistance: Measured) throws -> MeasuredOutImage {
        var oOut = rm_paraxial_measured_out_image()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_image_u(focalLength.cValue, objectDistance.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutImage(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensImagePropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutImage, Double> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_paraxial_measured_out_image()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thin_lens_image_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutImage(oOut), gradient: gradient)
    }

    /// Abbe number with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func abbeNumberUncertain(indexD: Measured, indexF: Measured, indexC: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_abbe_number_u(indexD.cValue, indexF.cValue, indexC.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func abbeNumberPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 3)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_abbe_number_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Partial dispersion with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func partialDispersionUncertain(indexShort: Measured, indexLong: Measured, indexF: Measured, indexC: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_partial_dispersion_u(indexShort.cValue, indexLong.cValue, indexF.cValue, indexC.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func partialDispersionPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_partial_dispersion_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Axial colour with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func axialColourUncertain(focalLength: Measured, abbe: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_axial_colour_u(focalLength.cValue, abbe.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func axialColourPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 2)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_axial_colour_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Achromat powers with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func achromatPowersUncertain(power: Measured, abbe1: Measured, abbe2: Measured) throws -> (power1: MeasuredOut, power2: MeasuredOut) {
        var oOutPower1 = rm_measured_out()
        var oOutPower2 = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_achromat_powers_u(power.cValue, abbe1.cValue, abbe2.cValue, &oOutPower1, &oOutPower2, &detail)
        try raiseIfFailed(code, detail)
        return (power1: MeasuredOut(oOutPower1), power2: MeasuredOut(oOutPower2))
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func achromatPowersPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<(power1: MeasuredOut, power2: MeasuredOut), Double> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 6)
        var oOutPower1 = rm_measured_out()
        var oOutPower2 = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_achromat_powers_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOutPower1, &oOutPower2, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: (power1: MeasuredOut(oOutPower1), power2: MeasuredOut(oOutPower2)), gradient: gradient)
    }

    /// Secondary spectrum with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func secondarySpectrumUncertain(focalLength: Measured, partial1: Measured, abbe1: Measured, partial2: Measured, abbe2: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_secondary_spectrum_u(focalLength.cValue, partial1.cValue, abbe1.cValue, partial2.cValue, abbe2.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func secondarySpectrumPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 5)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_secondary_spectrum_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Surface Seidel sums with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func surfaceSeidelUncertain(curvature: Measured, indexBefore: Measured, indexAfter: Measured, marginal: MeasuredRay, chief: MeasuredRay) throws -> MeasuredOutSeidelSums {
        var marginalC = marginal.cValue
        var chiefC = chief.cValue
        var oOut = rm_paraxial_measured_out_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_surface_seidel_u(curvature.cValue, indexBefore.cValue, indexAfter.cValue, &marginalC, &chiefC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutSeidelSums(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func surfaceSeidelPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutSeidelSums, Double> {
        guard values.count == 7, stdDev.count == 7, corr == nil || corr?.count == 49 else {
        throw badInput("values", "needs 7 values, 7 standard deviations and a 7 by 7 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 35)
        var oOut = rm_paraxial_measured_out_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_surface_seidel_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutSeidelSums(oOut), gradient: gradient)
    }

    /// Stop-shifted Seidel sums with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func stopShiftSeidelUncertain(sums: MeasuredSeidelSums, e: Measured) throws -> MeasuredOutSeidelSums {
        var sumsC = sums.cValue
        var oOut = rm_paraxial_measured_out_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_stop_shift_seidel_u(&sumsC, e.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutSeidelSums(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func stopShiftSeidelPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutSeidelSums, Double> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 30)
        var oOut = rm_paraxial_measured_out_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_stop_shift_seidel_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutSeidelSums(oOut), gradient: gradient)
    }

    /// Thin lens Seidel sums with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensSeidelUncertain(power: Measured, lensIndex: Measured, shape: Measured, position: Measured, height: Measured, lagrange: Measured) throws -> MeasuredOutSeidelSums {
        var oOut = rm_paraxial_measured_out_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_seidel_u(power.cValue, lensIndex.cValue, shape.cValue, position.cValue, height.cValue, lagrange.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutSeidelSums(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensSeidelPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutSeidelSums, Double> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 30)
        var oOut = rm_paraxial_measured_out_seidel_sums()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thin_lens_seidel_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutSeidelSums(oOut), gradient: gradient)
    }

    /// Best-form shape with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func bestFormShapeUncertain(lensIndex: Measured, position: Measured) throws -> MeasuredOut {
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_best_form_shape_u(lensIndex.cValue, position.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func bestFormShapePropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 2)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_best_form_shape_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Compose matrices with measured elements.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func composeUncertain(second: MeasuredRayMatrix, first: MeasuredRayMatrix) throws -> MeasuredOutRayMatrix {
        var secondC = second.cValue
        var firstC = first.cValue
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_compose_u(&secondC, &firstC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrix(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func composePropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRayMatrix, Double> {
        guard values.count == 8, stdDev.count == 8, corr == nil || corr?.count == 64 else {
        throw badInput("values", "needs 8 values, 8 standard deviations and a 8 by 8 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 32)
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_compose_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrix(oOut), gradient: gradient)
    }

    /// Trace a ray with measured matrix and ray.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func traceRayUncertain(m: MeasuredRayMatrix, ray: MeasuredRay) throws -> MeasuredOutRay {
        var mC = m.cValue
        var rayC = ray.cValue
        var oOut = rm_paraxial_measured_out_ray()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_trace_ray_u(&mC, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRay(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func traceRayPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutRay, Double> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 12)
        var oOut = rm_paraxial_measured_out_ray()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_trace_ray_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRay(oOut), gradient: gradient)
    }

    /// Determinant of a ray matrix with measured elements.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func determinantUncertain(m: MeasuredRayMatrix) throws -> MeasuredOut {
        var mC = m.cValue
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_determinant_u(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func determinantPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_determinant_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Matrix power with measured elements; the power is exact.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixPowerUncertain(m: MeasuredRayMatrix, n: UInt32) throws -> MeasuredOutRayMatrix {
        var mC = m.cValue
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_matrix_power_u(&mC, n, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrix(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixPowerPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil, n: UInt32) throws -> Propagated<MeasuredOutRayMatrix, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 16)
        var oOut = rm_paraxial_measured_out_ray_matrix()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_matrix_power_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, n, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrix(oOut), gradient: gradient)
    }

    /// Transform q with measured matrix and q.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func transformQUncertain(m: MeasuredRayMatrix, q: MeasuredComplex) throws -> MeasuredOutComplex {
        var mC = m.cValue
        var qC = q.cValue
        var oOut = rm_paraxial_measured_out_complex()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_transform_q_u(&mC, &qC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutComplex(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func transformQPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutComplex, Double> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 12)
        var oOut = rm_paraxial_measured_out_complex()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_transform_q_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutComplex(oOut), gradient: gradient)
    }

    /// Mode overlap with measured q parameters.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeOverlapUncertain(q1: MeasuredComplex, q2: MeasuredComplex) throws -> MeasuredOut {
        var q1C = q1.cValue
        var q2C = q2.cValue
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mode_overlap_u(&q1C, &q2C, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeOverlapPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_mode_overlap_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Round-trip q with measured matrix.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripQUncertain(m: MeasuredRayMatrix) throws -> MeasuredOutComplex {
        var mC = m.cValue
        var oOut = rm_paraxial_measured_out_complex()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_q_u(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutComplex(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripQPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOutComplex, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 8)
        var oOut = rm_paraxial_measured_out_complex()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_round_trip_q_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutComplex(oOut), gradient: gradient)
    }

    /// Round-trip Gouy phase with measured matrix.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripGouyUncertain(m: MeasuredRayMatrix) throws -> MeasuredOut {
        var mC = m.cValue
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_gouy_u(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripGouyPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_round_trip_gouy_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Round-trip stability with measured matrix.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripStabilityUncertain(m: MeasuredRayMatrix) throws -> MeasuredOut {
        var mC = m.cValue
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_stability_u(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOut(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripStabilityPropagate(values: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagated<MeasuredOut, Double> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Double](repeating: 0, count: 4)
        var oOut = rm_measured_out()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_round_trip_stability_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOut(oOut), gradient: gradient)
    }

    /// Free propagation matrix with measured distance.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func propagationUncertain(distance: MeasuredF32) throws -> MeasuredOutRayMatrixF32 {
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_propagation_f32_u(distance.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrixF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func propagationPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayMatrixF32, Float> {
        guard values.count == 1, stdDev.count == 1, corr == nil || corr?.count == 1 else {
        throw badInput("values", "needs 1 values, 1 standard deviations and a 1 by 1 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_propagation_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrixF32(oOut), gradient: gradient)
    }

    /// Thin lens matrix with measured focal length.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensUncertain(focalLength: MeasuredF32) throws -> MeasuredOutRayMatrixF32 {
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_f32_u(focalLength.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrixF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayMatrixF32, Float> {
        guard values.count == 1, stdDev.count == 1, corr == nil || corr?.count == 1 else {
        throw badInput("values", "needs 1 values, 1 standard deviations and a 1 by 1 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thin_lens_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrixF32(oOut), gradient: gradient)
    }

    /// Curved mirror matrix with measured curvature.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedMirrorUncertain(curvature: MeasuredF32) throws -> MeasuredOutRayMatrixF32 {
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_curved_mirror_f32_u(curvature.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrixF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedMirrorPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayMatrixF32, Float> {
        guard values.count == 1, stdDev.count == 1, corr == nil || corr?.count == 1 else {
        throw badInput("values", "needs 1 values, 1 standard deviations and a 1 by 1 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_curved_mirror_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrixF32(oOut), gradient: gradient)
    }

    /// Refracting interface matrix with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedInterfaceUncertain(curvature: MeasuredF32, indexBefore: MeasuredF32, indexAfter: MeasuredF32) throws -> MeasuredOutRayMatrixF32 {
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_curved_interface_f32_u(curvature.cValue, indexBefore.cValue, indexAfter.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrixF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func curvedInterfacePropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayMatrixF32, Float> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 12)
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_curved_interface_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrixF32(oOut), gradient: gradient)
    }

    /// Graded-index medium matrix with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func grinMediumUncertain(length: MeasuredF32, gradient: MeasuredF32) throws -> MeasuredOutRayMatrixF32 {
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_grin_medium_f32_u(length.cValue, gradient.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrixF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func grinMediumPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayMatrixF32, Float> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 8)
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_grin_medium_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrixF32(oOut), gradient: gradient)
    }

    /// Real ray after a straight path, measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realTransferUncertain(distance: MeasuredF32, ray: MeasuredRayF32) throws -> MeasuredOutRayF32 {
        var rayC = ray.cValue
        var oOut = rm_paraxial_measured_out_ray_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_real_transfer_f32_u(distance.cValue, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realTransferPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayF32, Float> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 6)
        var oOut = rm_paraxial_measured_out_ray_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_real_transfer_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayF32(oOut), gradient: gradient)
    }

    /// Refracted real ray, measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realRefractUncertain(curvature: MeasuredF32, indexBefore: MeasuredF32, indexAfter: MeasuredF32, ray: MeasuredRayF32) throws -> MeasuredOutRayF32 {
        var rayC = ray.cValue
        var oOut = rm_paraxial_measured_out_ray_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_real_refract_f32_u(curvature.cValue, indexBefore.cValue, indexAfter.cValue, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func realRefractPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayF32, Float> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 10)
        var oOut = rm_paraxial_measured_out_ray_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_real_refract_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayF32(oOut), gradient: gradient)
    }

    /// Rayleigh range with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangeUncertain(waistRadius: MeasuredF32, wavelength: MeasuredF32, index: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_rayleigh_range_f32_u(waistRadius.cValue, wavelength.cValue, index.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangePropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 3)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_rayleigh_range_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Beam radius with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func beamRadiusUncertain(waistRadius: MeasuredF32, rayleighRange: MeasuredF32, z: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_beam_radius_f32_u(waistRadius.cValue, rayleighRange.cValue, z.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func beamRadiusPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 3)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_beam_radius_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Wavefront curvature with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func wavefrontCurvatureUncertain(rayleighRange: MeasuredF32, z: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_wavefront_curvature_f32_u(rayleighRange.cValue, z.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func wavefrontCurvaturePropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 2)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_wavefront_curvature_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Gouy phase with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseUncertain(rayleighRange: MeasuredF32, z: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_f32_u(rayleighRange.cValue, z.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhasePropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 2)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_gouy_phase_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Divergence half-angle with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngleUncertain(waistRadius: MeasuredF32, wavelength: MeasuredF32, index: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_divergence_half_angle_f32_u(waistRadius.cValue, wavelength.cValue, index.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAnglePropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 3)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_divergence_half_angle_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Waist from beam radius and curvature, measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistFromBeamUncertain(beamRadius: MeasuredF32, curvature: MeasuredF32, wavelength: MeasuredF32, index: MeasuredF32) throws -> MeasuredOutWaistF32 {
        var oOut = rm_paraxial_measured_out_waist_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_waist_from_beam_f32_u(beamRadius.cValue, curvature.cValue, wavelength.cValue, index.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutWaistF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistFromBeamPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutWaistF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 8)
        var oOut = rm_paraxial_measured_out_waist_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_waist_from_beam_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutWaistF32(oOut), gradient: gradient)
    }

    /// M-squared Rayleigh range with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangeM2Uncertain(waistRadius: MeasuredF32, wavelength: MeasuredF32, index: MeasuredF32, m2: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_rayleigh_range_m2_f32_u(waistRadius.cValue, wavelength.cValue, index.cValue, m2.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func rayleighRangeM2Propagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_rayleigh_range_m2_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// M-squared divergence half-angle with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngleM2Uncertain(waistRadius: MeasuredF32, wavelength: MeasuredF32, index: MeasuredF32, m2: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_divergence_half_angle_m2_f32_u(waistRadius.cValue, wavelength.cValue, index.cValue, m2.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func divergenceHalfAngleM2Propagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_divergence_half_angle_m2_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Hermite-Gauss Gouy phase with measured inputs; orders are exact.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseHermiteGaussUncertain(rayleighRange: MeasuredF32, z: MeasuredF32, m: UInt32, n: UInt32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_hermite_gauss_f32_u(rayleighRange.cValue, z.cValue, m, n, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseHermiteGaussPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil, m: UInt32, n: UInt32) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 2)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_gouy_phase_hermite_gauss_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, m, n, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Laguerre-Gauss Gouy phase with measured inputs; orders are exact.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseLaguerreGaussUncertain(rayleighRange: MeasuredF32, z: MeasuredF32, p: UInt32, l: Int32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_laguerre_gauss_f32_u(rayleighRange.cValue, z.cValue, p, l, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseLaguerreGaussPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil, p: UInt32, l: Int32) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 2)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_gouy_phase_laguerre_gauss_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, p, l, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Output waist with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistAfterSystemUncertain(m: MeasuredRayMatrixF32, waist: MeasuredWaistF32, wavelength: MeasuredF32, indexIn: MeasuredF32, indexOut: MeasuredF32) throws -> MeasuredOutWaistF32 {
        var mC = m.cValue
        var waistC = waist.cValue
        var oOut = rm_paraxial_measured_out_waist_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_waist_after_system_f32_u(&mC, &waistC, wavelength.cValue, indexIn.cValue, indexOut.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutWaistF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func waistAfterSystemPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutWaistF32, Float> {
        guard values.count == 9, stdDev.count == 9, corr == nil || corr?.count == 81 else {
        throw badInput("values", "needs 9 values, 9 standard deviations and a 9 by 9 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 18)
        var oOut = rm_paraxial_measured_out_waist_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_waist_after_system_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutWaistF32(oOut), gradient: gradient)
    }

    /// Mode matching distances with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeMatchingDistancesUncertain(waistIn: MeasuredF32, waistOut: MeasuredF32, focalLength: MeasuredF32, wavelength: MeasuredF32, index: MeasuredF32) throws -> (distanceIn: MeasuredOutF32, distanceOut: MeasuredOutF32) {
        var oOutDistanceIn = rm_measured_out_f32()
        var oOutDistanceOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mode_matching_distances_f32_u(waistIn.cValue, waistOut.cValue, focalLength.cValue, wavelength.cValue, index.cValue, &oOutDistanceIn, &oOutDistanceOut, &detail)
        try raiseIfFailed(code, detail)
        return (distanceIn: MeasuredOutF32(oOutDistanceIn), distanceOut: MeasuredOutF32(oOutDistanceOut))
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeMatchingDistancesPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<(distanceIn: MeasuredOutF32, distanceOut: MeasuredOutF32), Float> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 10)
        var oOutDistanceIn = rm_measured_out_f32()
        var oOutDistanceOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_mode_matching_distances_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOutDistanceIn, &oOutDistanceOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: (distanceIn: MeasuredOutF32(oOutDistanceIn), distanceOut: MeasuredOutF32(oOutDistanceOut)), gradient: gradient)
    }

    /// System image with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemImageUncertain(m: MeasuredRayMatrixF32, objectDistance: MeasuredF32) throws -> MeasuredOutImageF32 {
        var mC = m.cValue
        var oOut = rm_paraxial_measured_out_image_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_system_image_f32_u(&mC, objectDistance.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutImageF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func systemImagePropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutImageF32, Float> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 10)
        var oOut = rm_paraxial_measured_out_image_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_system_image_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutImageF32(oOut), gradient: gradient)
    }

    /// Cardinal points with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cardinalPointsUncertain(m: MeasuredRayMatrixF32, indexIn: MeasuredF32, indexOut: MeasuredF32) throws -> MeasuredOutCardinalPointsF32 {
        var mC = m.cValue
        var oOut = rm_paraxial_measured_out_cardinal_points_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_cardinal_points_f32_u(&mC, indexIn.cValue, indexOut.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutCardinalPointsF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cardinalPointsPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutCardinalPointsF32, Float> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 42)
        var oOut = rm_paraxial_measured_out_cardinal_points_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_cardinal_points_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutCardinalPointsF32(oOut), gradient: gradient)
    }

    /// Matrix from cardinal points with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixFromCardinalUncertain(power: MeasuredF32, frontPrincipalPoint: MeasuredF32, backPrincipalPoint: MeasuredF32, indexIn: MeasuredF32, indexOut: MeasuredF32) throws -> MeasuredOutRayMatrixF32 {
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_matrix_from_cardinal_f32_u(power.cValue, frontPrincipalPoint.cValue, backPrincipalPoint.cValue, indexIn.cValue, indexOut.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrixF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixFromCardinalPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayMatrixF32, Float> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 20)
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_matrix_from_cardinal_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrixF32(oOut), gradient: gradient)
    }

    /// Cavity g parameter with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gParameterUncertain(length: MeasuredF32, curvature: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_g_parameter_f32_u(length.cValue, curvature.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gParameterPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 2)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_g_parameter_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// One-pass cavity Gouy phase with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseOnePassUncertain(length: MeasuredF32, curvature1: MeasuredF32, curvature2: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_gouy_phase_one_pass_f32_u(length.cValue, curvature1.cValue, curvature2.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func gouyPhaseOnePassPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 3)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_gouy_phase_one_pass_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Cavity waist with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cavityWaistUncertain(length: MeasuredF32, curvature1: MeasuredF32, curvature2: MeasuredF32, wavelength: MeasuredF32) throws -> MeasuredOutWaistF32 {
        var oOut = rm_paraxial_measured_out_waist_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_cavity_waist_f32_u(length.cValue, curvature1.cValue, curvature2.cValue, wavelength.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutWaistF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func cavityWaistPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutWaistF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 8)
        var oOut = rm_paraxial_measured_out_waist_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_cavity_waist_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutWaistF32(oOut), gradient: gradient)
    }

    /// Mirror spot radii with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func mirrorSpotRadiiUncertain(length: MeasuredF32, curvature1: MeasuredF32, curvature2: MeasuredF32, wavelength: MeasuredF32) throws -> (mirror1: MeasuredOutF32, mirror2: MeasuredOutF32) {
        var oOutMirror1 = rm_measured_out_f32()
        var oOutMirror2 = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mirror_spot_radii_f32_u(length.cValue, curvature1.cValue, curvature2.cValue, wavelength.cValue, &oOutMirror1, &oOutMirror2, &detail)
        try raiseIfFailed(code, detail)
        return (mirror1: MeasuredOutF32(oOutMirror1), mirror2: MeasuredOutF32(oOutMirror2))
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func mirrorSpotRadiiPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<(mirror1: MeasuredOutF32, mirror2: MeasuredOutF32), Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 8)
        var oOutMirror1 = rm_measured_out_f32()
        var oOutMirror2 = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_mirror_spot_radii_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOutMirror1, &oOutMirror2, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: (mirror1: MeasuredOutF32(oOutMirror1), mirror2: MeasuredOutF32(oOutMirror2)), gradient: gradient)
    }

    /// Thick lens matrix with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensMatrixUncertain(curvature1: MeasuredF32, curvature2: MeasuredF32, thickness: MeasuredF32, lensIndex: MeasuredF32, mediumIndex: MeasuredF32) throws -> MeasuredOutRayMatrixF32 {
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thick_lens_matrix_f32_u(curvature1.cValue, curvature2.cValue, thickness.cValue, lensIndex.cValue, mediumIndex.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrixF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensMatrixPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayMatrixF32, Float> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 20)
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thick_lens_matrix_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrixF32(oOut), gradient: gradient)
    }

    /// Thick lens focal length with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensFocalLengthUncertain(curvature1: MeasuredF32, curvature2: MeasuredF32, thickness: MeasuredF32, lensIndex: MeasuredF32, mediumIndex: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thick_lens_focal_length_f32_u(curvature1.cValue, curvature2.cValue, thickness.cValue, lensIndex.cValue, mediumIndex.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thickLensFocalLengthPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 5)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thick_lens_focal_length_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Thin lens image with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensImageUncertain(focalLength: MeasuredF32, objectDistance: MeasuredF32) throws -> MeasuredOutImageF32 {
        var oOut = rm_paraxial_measured_out_image_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_image_f32_u(focalLength.cValue, objectDistance.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutImageF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensImagePropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutImageF32, Float> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_paraxial_measured_out_image_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thin_lens_image_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutImageF32(oOut), gradient: gradient)
    }

    /// Abbe number with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func abbeNumberUncertain(indexD: MeasuredF32, indexF: MeasuredF32, indexC: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_abbe_number_f32_u(indexD.cValue, indexF.cValue, indexC.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func abbeNumberPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 3)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_abbe_number_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Partial dispersion with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func partialDispersionUncertain(indexShort: MeasuredF32, indexLong: MeasuredF32, indexF: MeasuredF32, indexC: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_partial_dispersion_f32_u(indexShort.cValue, indexLong.cValue, indexF.cValue, indexC.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func partialDispersionPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_partial_dispersion_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Axial colour with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func axialColourUncertain(focalLength: MeasuredF32, abbe: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_axial_colour_f32_u(focalLength.cValue, abbe.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func axialColourPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 2)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_axial_colour_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Achromat powers with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func achromatPowersUncertain(power: MeasuredF32, abbe1: MeasuredF32, abbe2: MeasuredF32) throws -> (power1: MeasuredOutF32, power2: MeasuredOutF32) {
        var oOutPower1 = rm_measured_out_f32()
        var oOutPower2 = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_achromat_powers_f32_u(power.cValue, abbe1.cValue, abbe2.cValue, &oOutPower1, &oOutPower2, &detail)
        try raiseIfFailed(code, detail)
        return (power1: MeasuredOutF32(oOutPower1), power2: MeasuredOutF32(oOutPower2))
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func achromatPowersPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<(power1: MeasuredOutF32, power2: MeasuredOutF32), Float> {
        guard values.count == 3, stdDev.count == 3, corr == nil || corr?.count == 9 else {
        throw badInput("values", "needs 3 values, 3 standard deviations and a 3 by 3 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 6)
        var oOutPower1 = rm_measured_out_f32()
        var oOutPower2 = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_achromat_powers_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOutPower1, &oOutPower2, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: (power1: MeasuredOutF32(oOutPower1), power2: MeasuredOutF32(oOutPower2)), gradient: gradient)
    }

    /// Secondary spectrum with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func secondarySpectrumUncertain(focalLength: MeasuredF32, partial1: MeasuredF32, abbe1: MeasuredF32, partial2: MeasuredF32, abbe2: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_secondary_spectrum_f32_u(focalLength.cValue, partial1.cValue, abbe1.cValue, partial2.cValue, abbe2.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func secondarySpectrumPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 5, stdDev.count == 5, corr == nil || corr?.count == 25 else {
        throw badInput("values", "needs 5 values, 5 standard deviations and a 5 by 5 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 5)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_secondary_spectrum_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Surface Seidel sums with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func surfaceSeidelUncertain(curvature: MeasuredF32, indexBefore: MeasuredF32, indexAfter: MeasuredF32, marginal: MeasuredRayF32, chief: MeasuredRayF32) throws -> MeasuredOutSeidelSumsF32 {
        var marginalC = marginal.cValue
        var chiefC = chief.cValue
        var oOut = rm_paraxial_measured_out_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_surface_seidel_f32_u(curvature.cValue, indexBefore.cValue, indexAfter.cValue, &marginalC, &chiefC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutSeidelSumsF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func surfaceSeidelPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutSeidelSumsF32, Float> {
        guard values.count == 7, stdDev.count == 7, corr == nil || corr?.count == 49 else {
        throw badInput("values", "needs 7 values, 7 standard deviations and a 7 by 7 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 35)
        var oOut = rm_paraxial_measured_out_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_surface_seidel_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutSeidelSumsF32(oOut), gradient: gradient)
    }

    /// Stop-shifted Seidel sums with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func stopShiftSeidelUncertain(sums: MeasuredSeidelSumsF32, e: MeasuredF32) throws -> MeasuredOutSeidelSumsF32 {
        var sumsC = sums.cValue
        var oOut = rm_paraxial_measured_out_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_stop_shift_seidel_f32_u(&sumsC, e.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutSeidelSumsF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func stopShiftSeidelPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutSeidelSumsF32, Float> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 30)
        var oOut = rm_paraxial_measured_out_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_stop_shift_seidel_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutSeidelSumsF32(oOut), gradient: gradient)
    }

    /// Thin lens Seidel sums with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensSeidelUncertain(power: MeasuredF32, lensIndex: MeasuredF32, shape: MeasuredF32, position: MeasuredF32, height: MeasuredF32, lagrange: MeasuredF32) throws -> MeasuredOutSeidelSumsF32 {
        var oOut = rm_paraxial_measured_out_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_thin_lens_seidel_f32_u(power.cValue, lensIndex.cValue, shape.cValue, position.cValue, height.cValue, lagrange.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutSeidelSumsF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func thinLensSeidelPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutSeidelSumsF32, Float> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 30)
        var oOut = rm_paraxial_measured_out_seidel_sums_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_thin_lens_seidel_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutSeidelSumsF32(oOut), gradient: gradient)
    }

    /// Best-form shape with measured inputs.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func bestFormShapeUncertain(lensIndex: MeasuredF32, position: MeasuredF32) throws -> MeasuredOutF32 {
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_best_form_shape_f32_u(lensIndex.cValue, position.cValue, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func bestFormShapePropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 2, stdDev.count == 2, corr == nil || corr?.count == 4 else {
        throw badInput("values", "needs 2 values, 2 standard deviations and a 2 by 2 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 2)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_best_form_shape_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Compose matrices with measured elements.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func composeUncertain(second: MeasuredRayMatrixF32, first: MeasuredRayMatrixF32) throws -> MeasuredOutRayMatrixF32 {
        var secondC = second.cValue
        var firstC = first.cValue
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_compose_f32_u(&secondC, &firstC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrixF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func composePropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayMatrixF32, Float> {
        guard values.count == 8, stdDev.count == 8, corr == nil || corr?.count == 64 else {
        throw badInput("values", "needs 8 values, 8 standard deviations and a 8 by 8 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 32)
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_compose_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrixF32(oOut), gradient: gradient)
    }

    /// Trace a ray with measured matrix and ray.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func traceRayUncertain(m: MeasuredRayMatrixF32, ray: MeasuredRayF32) throws -> MeasuredOutRayF32 {
        var mC = m.cValue
        var rayC = ray.cValue
        var oOut = rm_paraxial_measured_out_ray_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_trace_ray_f32_u(&mC, &rayC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func traceRayPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutRayF32, Float> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 12)
        var oOut = rm_paraxial_measured_out_ray_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_trace_ray_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayF32(oOut), gradient: gradient)
    }

    /// Determinant of a ray matrix with measured elements.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func determinantUncertain(m: MeasuredRayMatrixF32) throws -> MeasuredOutF32 {
        var mC = m.cValue
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_determinant_f32_u(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func determinantPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_determinant_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Matrix power with measured elements; the power is exact.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixPowerUncertain(m: MeasuredRayMatrixF32, n: UInt32) throws -> MeasuredOutRayMatrixF32 {
        var mC = m.cValue
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_matrix_power_f32_u(&mC, n, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutRayMatrixF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func matrixPowerPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil, n: UInt32) throws -> Propagated<MeasuredOutRayMatrixF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 16)
        var oOut = rm_paraxial_measured_out_ray_matrix_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_matrix_power_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, n, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutRayMatrixF32(oOut), gradient: gradient)
    }

    /// Transform q with measured matrix and q.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func transformQUncertain(m: MeasuredRayMatrixF32, q: MeasuredComplexF32) throws -> MeasuredOutComplexF32 {
        var mC = m.cValue
        var qC = q.cValue
        var oOut = rm_paraxial_measured_out_complex_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_transform_q_f32_u(&mC, &qC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutComplexF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func transformQPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutComplexF32, Float> {
        guard values.count == 6, stdDev.count == 6, corr == nil || corr?.count == 36 else {
        throw badInput("values", "needs 6 values, 6 standard deviations and a 6 by 6 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 12)
        var oOut = rm_paraxial_measured_out_complex_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_transform_q_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutComplexF32(oOut), gradient: gradient)
    }

    /// Mode overlap with measured q parameters.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeOverlapUncertain(q1: MeasuredComplexF32, q2: MeasuredComplexF32) throws -> MeasuredOutF32 {
        var q1C = q1.cValue
        var q2C = q2.cValue
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_mode_overlap_f32_u(&q1C, &q2C, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func modeOverlapPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_mode_overlap_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Round-trip q with measured matrix.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripQUncertain(m: MeasuredRayMatrixF32) throws -> MeasuredOutComplexF32 {
        var mC = m.cValue
        var oOut = rm_paraxial_measured_out_complex_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_q_f32_u(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutComplexF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripQPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutComplexF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 8)
        var oOut = rm_paraxial_measured_out_complex_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_round_trip_q_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutComplexF32(oOut), gradient: gradient)
    }

    /// Round-trip Gouy phase with measured matrix.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripGouyUncertain(m: MeasuredRayMatrixF32) throws -> MeasuredOutF32 {
        var mC = m.cValue
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_gouy_f32_u(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripGouyPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_round_trip_gouy_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }

    /// Round-trip stability with measured matrix.
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripStabilityUncertain(m: MeasuredRayMatrixF32) throws -> MeasuredOutF32 {
        var mC = m.cValue
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = rm_paraxial_round_trip_stability_f32_u(&mC, &oOut, &detail)
        try raiseIfFailed(code, detail)
        return MeasuredOutF32(oOut)
    }

    /// Propagates the standard deviations of the inputs, with an optional correlation matrix `corr` (row by row).
    /// Throws `ParaxialError` when the library rejects an input or has no value.
    public static func roundTripStabilityPropagate(values: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> Propagated<MeasuredOutF32, Float> {
        guard values.count == 4, stdDev.count == 4, corr == nil || corr?.count == 16 else {
        throw badInput("values", "needs 4 values, 4 standard deviations and a 4 by 4 correlation matrix")
    }
        var gradient = [Float](repeating: 0, count: 4)
        var oOut = rm_measured_out_f32()
        var detail = rm_paraxial_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { valuesP in stdDev.withUnsafeBufferPointer { stdDevP in withOptionalBuffer(corr) { corrP in rm_paraxial_round_trip_stability_f32_propagate(valuesP.baseAddress, stdDevP.baseAddress, corrP, &oOut, &gradient, &detail) } } }
        try raiseIfFailed(code, detail)
        return Propagated(result: MeasuredOutF32(oOut), gradient: gradient)
    }
}
