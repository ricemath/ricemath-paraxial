// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import RiceMathParaxial

/// The result fields of each function that has a replay call.
let replayFields: [String: [String]] = [
        "propagation": ["a", "b", "c", "d"],
        "thin_lens": ["a", "b", "c", "d"],
        "curved_mirror": ["a", "b", "c", "d"],
        "curved_interface": ["a", "b", "c", "d"],
        "compose": ["a", "b", "c", "d"],
        "trace_ray": ["height", "slope"],
        "determinant": ["-"],
        "rayleigh_range": ["-"],
        "beam_radius": ["-"],
        "wavefront_curvature": ["-"],
        "gouy_phase": ["-"],
        "divergence_half_angle": ["-"],
        "waist_from_beam": ["radius", "position"],
        "transform_q": ["re", "im"],
        "waist_after_system": ["radius", "position"],
        "g_parameter": ["-"],
        "cavity_waist": ["radius", "position"],
        "gouy_phase_one_pass": ["-"],
        "thick_lens_matrix": ["a", "b", "c", "d"],
        "thick_lens_focal_length": ["-"],
        "thin_lens_image": ["distance", "magnification"],
        "cardinal_points": ["power", "front_focal_point", "back_focal_point", "front_principal_point", "back_principal_point", "front_nodal_point", "back_nodal_point"],
        "surface_seidel": ["spherical", "coma", "astigmatism", "petzval", "distortion"],
        "grin_medium": ["a", "b", "c", "d"],
        "real_refract": ["height", "slope"],
        "real_transfer": ["height", "slope"],
        "abbe_number": ["-"],
        "partial_dispersion": ["-"],
        "axial_colour": ["-"],
        "secondary_spectrum": ["-"],
        "stop_shift_seidel": ["spherical", "coma", "astigmatism", "petzval", "distortion"],
        "thin_lens_seidel": ["spherical", "coma", "astigmatism", "petzval", "distortion"],
        "best_form_shape": ["-"],
        "mode_overlap": ["-"],
        "system_image": ["distance", "magnification"],
        "matrix_from_cardinal": ["a", "b", "c", "d"],
        "round_trip_stability": ["-"],
        "round_trip_q": ["re", "im"],
        "round_trip_gouy": ["-"],
        "rayleigh_range_m2": ["-"],
        "divergence_half_angle_m2": ["-"],
        "gouy_phase_hermite_gauss": ["-"],
        "gouy_phase_laguerre_gauss": ["-"],
        "matrix_power": ["a", "b", "c", "d"],
        "hermite_gauss_amplitude": ["re", "im"],
        "hermite_gauss_intensity": ["-"],
        "laguerre_gauss_amplitude": ["re", "im"],
        "laguerre_gauss_intensity": ["-"],
        "elliptical_gauss_amplitude": ["re", "im"],
        "mirror_spot_radii": ["mirror_1", "mirror_2"],
        "mode_matching_distances": ["distance_in", "distance_out"],
        "achromat_powers": ["power_1", "power_2"],
        "system_seidel": ["spherical", "coma", "astigmatism", "petzval", "distortion"],
        "system_matrix": ["a", "b", "c", "d"],
]

/// Calls one function with a flat list of numbers. Gives nil for an unknown name.
func replayCall(_ name: String, _ a: [Double], f32: Bool) throws -> [Double]? {
        if f32 == false {
            switch name {
            case "propagation":
            let r = try Paraxial.propagation(distance: a[0])
            return r.flat
            case "thin_lens":
            let r = try Paraxial.thinLens(focalLength: a[0])
            return r.flat
            case "curved_mirror":
            let r = try Paraxial.curvedMirror(curvature: a[0])
            return r.flat
            case "curved_interface":
            let r = try Paraxial.curvedInterface(curvature: a[0], indexBefore: a[1], indexAfter: a[2])
            return r.flat
            case "compose":
            let r = try Paraxial.compose(second: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]), first: RayMatrix(a: a[4], b: a[5], c: a[6], d: a[7]))
            return r.flat
            case "trace_ray":
            let r = try Paraxial.traceRay(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]), ray: Ray(height: a[4], slope: a[5]))
            return r.flat
            case "determinant":
            let r = try Paraxial.determinant(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]))
            return [Double(r)]
            case "rayleigh_range":
            let r = try Paraxial.rayleighRange(waistRadius: a[0], wavelength: a[1], index: a[2])
            return [Double(r)]
            case "beam_radius":
            let r = try Paraxial.beamRadius(waistRadius: a[0], rayleighRange: a[1], z: a[2])
            return [Double(r)]
            case "wavefront_curvature":
            let r = try Paraxial.wavefrontCurvature(rayleighRange: a[0], z: a[1])
            return [Double(r)]
            case "gouy_phase":
            let r = try Paraxial.gouyPhase(rayleighRange: a[0], z: a[1])
            return [Double(r)]
            case "divergence_half_angle":
            let r = try Paraxial.divergenceHalfAngle(waistRadius: a[0], wavelength: a[1], index: a[2])
            return [Double(r)]
            case "waist_from_beam":
            let r = try Paraxial.waistFromBeam(beamRadius: a[0], curvature: a[1], wavelength: a[2], index: a[3])
            return r.flat
            case "transform_q":
            let r = try Paraxial.transformQ(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]), q: Complex(re: a[4], im: a[5]))
            return r.flat
            case "waist_after_system":
            let r = try Paraxial.waistAfterSystem(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]), waist: Waist(radius: a[4], position: a[5]), wavelength: a[6], indexIn: a[7], indexOut: a[8])
            return r.flat
            case "g_parameter":
            let r = try Paraxial.gParameter(length: a[0], curvature: a[1])
            return [Double(r)]
            case "cavity_waist":
            let r = try Paraxial.cavityWaist(length: a[0], curvature1: a[1], curvature2: a[2], wavelength: a[3])
            return r.flat
            case "gouy_phase_one_pass":
            let r = try Paraxial.gouyPhaseOnePass(length: a[0], curvature1: a[1], curvature2: a[2])
            return [Double(r)]
            case "thick_lens_matrix":
            let r = try Paraxial.thickLensMatrix(curvature1: a[0], curvature2: a[1], thickness: a[2], lensIndex: a[3], mediumIndex: a[4])
            return r.flat
            case "thick_lens_focal_length":
            let r = try Paraxial.thickLensFocalLength(curvature1: a[0], curvature2: a[1], thickness: a[2], lensIndex: a[3], mediumIndex: a[4])
            return [Double(r)]
            case "thin_lens_image":
            let r = try Paraxial.thinLensImage(focalLength: a[0], objectDistance: a[1])
            return r.flat
            case "cardinal_points":
            let r = try Paraxial.cardinalPoints(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]), indexIn: a[4], indexOut: a[5])
            return r.flat
            case "surface_seidel":
            let r = try Paraxial.surfaceSeidel(curvature: a[0], indexBefore: a[1], indexAfter: a[2], marginal: Ray(height: a[3], slope: a[4]), chief: Ray(height: a[5], slope: a[6]))
            return r.flat
            case "grin_medium":
            let r = try Paraxial.grinMedium(length: a[0], gradient: a[1])
            return r.flat
            case "real_refract":
            let r = try Paraxial.realRefract(curvature: a[0], indexBefore: a[1], indexAfter: a[2], ray: Ray(height: a[3], slope: a[4]))
            return r.flat
            case "real_transfer":
            let r = try Paraxial.realTransfer(distance: a[0], ray: Ray(height: a[1], slope: a[2]))
            return r.flat
            case "abbe_number":
            let r = try Paraxial.abbeNumber(indexD: a[0], indexF: a[1], indexC: a[2])
            return [Double(r)]
            case "partial_dispersion":
            let r = try Paraxial.partialDispersion(indexShort: a[0], indexLong: a[1], indexF: a[2], indexC: a[3])
            return [Double(r)]
            case "axial_colour":
            let r = try Paraxial.axialColour(focalLength: a[0], abbe: a[1])
            return [Double(r)]
            case "secondary_spectrum":
            let r = try Paraxial.secondarySpectrum(focalLength: a[0], partial1: a[1], abbe1: a[2], partial2: a[3], abbe2: a[4])
            return [Double(r)]
            case "stop_shift_seidel":
            let r = try Paraxial.stopShiftSeidel(sums: SeidelSums(spherical: a[0], coma: a[1], astigmatism: a[2], petzval: a[3], distortion: a[4]), e: a[5])
            return r.flat
            case "thin_lens_seidel":
            let r = try Paraxial.thinLensSeidel(power: a[0], lensIndex: a[1], shape: a[2], position: a[3], height: a[4], lagrange: a[5])
            return r.flat
            case "best_form_shape":
            let r = try Paraxial.bestFormShape(lensIndex: a[0], position: a[1])
            return [Double(r)]
            case "mode_overlap":
            let r = try Paraxial.modeOverlap(q1: Complex(re: a[0], im: a[1]), q2: Complex(re: a[2], im: a[3]))
            return [Double(r)]
            case "system_image":
            let r = try Paraxial.systemImage(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]), objectDistance: a[4])
            return r.flat
            case "matrix_from_cardinal":
            let r = try Paraxial.matrixFromCardinal(power: a[0], frontPrincipalPoint: a[1], backPrincipalPoint: a[2], indexIn: a[3], indexOut: a[4])
            return r.flat
            case "round_trip_stability":
            let r = try Paraxial.roundTripStability(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]))
            return [Double(r)]
            case "round_trip_q":
            let r = try Paraxial.roundTripQ(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]))
            return r.flat
            case "round_trip_gouy":
            let r = try Paraxial.roundTripGouy(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]))
            return [Double(r)]
            case "rayleigh_range_m2":
            let r = try Paraxial.rayleighRangeM2(waistRadius: a[0], wavelength: a[1], index: a[2], m2: a[3])
            return [Double(r)]
            case "divergence_half_angle_m2":
            let r = try Paraxial.divergenceHalfAngleM2(waistRadius: a[0], wavelength: a[1], index: a[2], m2: a[3])
            return [Double(r)]
            case "gouy_phase_hermite_gauss":
            let r = try Paraxial.gouyPhaseHermiteGauss(rayleighRange: a[0], z: a[1], m: UInt32(a[2]), n: UInt32(a[3]))
            return [Double(r)]
            case "gouy_phase_laguerre_gauss":
            let r = try Paraxial.gouyPhaseLaguerreGauss(rayleighRange: a[0], z: a[1], p: UInt32(a[2]), l: Int32(a[3]))
            return [Double(r)]
            case "matrix_power":
            let r = try Paraxial.matrixPower(m: RayMatrix(a: a[0], b: a[1], c: a[2], d: a[3]), n: UInt32(a[4]))
            return r.flat
            case "hermite_gauss_amplitude":
            let r = try Paraxial.hermiteGaussAmplitude(l: UInt32(a[0]), m: UInt32(a[1]), x: a[2], y: a[3], z: a[4], waistRadius: a[5], wavelength: a[6], index: a[7])
            return r.flat
            case "hermite_gauss_intensity":
            let r = try Paraxial.hermiteGaussIntensity(l: UInt32(a[0]), m: UInt32(a[1]), x: a[2], y: a[3], z: a[4], waistRadius: a[5], wavelength: a[6], index: a[7])
            return [Double(r)]
            case "laguerre_gauss_amplitude":
            let r = try Paraxial.laguerreGaussAmplitude(p: UInt32(a[0]), l: Int32(a[1]), r: a[2], phi: a[3], z: a[4], waistRadius: a[5], wavelength: a[6], index: a[7])
            return r.flat
            case "laguerre_gauss_intensity":
            let r = try Paraxial.laguerreGaussIntensity(p: UInt32(a[0]), l: Int32(a[1]), r: a[2], phi: a[3], z: a[4], waistRadius: a[5], wavelength: a[6], index: a[7])
            return [Double(r)]
            case "elliptical_gauss_amplitude":
            let r = try Paraxial.ellipticalGaussAmplitude(x: a[0], y: a[1], z: a[2], waistX: a[3], waistY: a[4], z0X: a[5], z0Y: a[6], wavelength: a[7], index: a[8])
            return r.flat
            case "mirror_spot_radii":
            let r = try Paraxial.mirrorSpotRadii(length: a[0], curvature1: a[1], curvature2: a[2], wavelength: a[3])
            return [Double(r.mirror1)] + [Double(r.mirror2)]
            case "mode_matching_distances":
            let r = try Paraxial.modeMatchingDistances(waistIn: a[0], waistOut: a[1], focalLength: a[2], wavelength: a[3], index: a[4])
            return [Double(r.distanceIn)] + [Double(r.distanceOut)]
            case "achromat_powers":
            let r = try Paraxial.achromatPowers(power: a[0], abbe1: a[1], abbe2: a[2])
            return [Double(r.power1)] + [Double(r.power2)]
            case "system_seidel":
            let n = (a.count - 4) / 3
            let cs = a[0..<n].map { Double($0) }
            let ix = a[n...(2 * n)].map { Double($0) }
            let gp = a[(2 * n + 1)..<(3 * n)].map { Double($0) }
            let m = a.count - 4
            let r1 = Ray(height: Double(a[m]), slope: Double(a[m + 1]))
            let r2 = Ray(height: Double(a[m + 2]), slope: Double(a[m + 3]))
            let r = try Paraxial.systemSeidel(curvatures: cs, indices: ix, gaps: gp, marginal: r1, chief: r2)
            return r.flat
            case "system_matrix":
            let els = stride(from: 0, to: a.count, by: 4).map { k in
                RayMatrix(a: Double(a[k]), b: Double(a[k + 1]), c: Double(a[k + 2]), d: Double(a[k + 3]))
            }
            let r = try Paraxial.systemMatrix(elements: els)
            return r.flat
            default: return nil
            }
        }
        if f32 == true {
            switch name {
            case "propagation":
            let r = try Paraxial.propagation(distance: Float(a[0]))
            return r.flat
            case "thin_lens":
            let r = try Paraxial.thinLens(focalLength: Float(a[0]))
            return r.flat
            case "curved_mirror":
            let r = try Paraxial.curvedMirror(curvature: Float(a[0]))
            return r.flat
            case "curved_interface":
            let r = try Paraxial.curvedInterface(curvature: Float(a[0]), indexBefore: Float(a[1]), indexAfter: Float(a[2]))
            return r.flat
            case "compose":
            let r = try Paraxial.compose(second: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])), first: RayMatrixF32(a: Float(a[4]), b: Float(a[5]), c: Float(a[6]), d: Float(a[7])))
            return r.flat
            case "trace_ray":
            let r = try Paraxial.traceRay(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])), ray: RayF32(height: Float(a[4]), slope: Float(a[5])))
            return r.flat
            case "determinant":
            let r = try Paraxial.determinant(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])))
            return [Double(r)]
            case "rayleigh_range":
            let r = try Paraxial.rayleighRange(waistRadius: Float(a[0]), wavelength: Float(a[1]), index: Float(a[2]))
            return [Double(r)]
            case "beam_radius":
            let r = try Paraxial.beamRadius(waistRadius: Float(a[0]), rayleighRange: Float(a[1]), z: Float(a[2]))
            return [Double(r)]
            case "wavefront_curvature":
            let r = try Paraxial.wavefrontCurvature(rayleighRange: Float(a[0]), z: Float(a[1]))
            return [Double(r)]
            case "gouy_phase":
            let r = try Paraxial.gouyPhase(rayleighRange: Float(a[0]), z: Float(a[1]))
            return [Double(r)]
            case "divergence_half_angle":
            let r = try Paraxial.divergenceHalfAngle(waistRadius: Float(a[0]), wavelength: Float(a[1]), index: Float(a[2]))
            return [Double(r)]
            case "waist_from_beam":
            let r = try Paraxial.waistFromBeam(beamRadius: Float(a[0]), curvature: Float(a[1]), wavelength: Float(a[2]), index: Float(a[3]))
            return r.flat
            case "transform_q":
            let r = try Paraxial.transformQ(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])), q: ComplexF32(re: Float(a[4]), im: Float(a[5])))
            return r.flat
            case "waist_after_system":
            let r = try Paraxial.waistAfterSystem(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])), waist: WaistF32(radius: Float(a[4]), position: Float(a[5])), wavelength: Float(a[6]), indexIn: Float(a[7]), indexOut: Float(a[8]))
            return r.flat
            case "g_parameter":
            let r = try Paraxial.gParameter(length: Float(a[0]), curvature: Float(a[1]))
            return [Double(r)]
            case "cavity_waist":
            let r = try Paraxial.cavityWaist(length: Float(a[0]), curvature1: Float(a[1]), curvature2: Float(a[2]), wavelength: Float(a[3]))
            return r.flat
            case "gouy_phase_one_pass":
            let r = try Paraxial.gouyPhaseOnePass(length: Float(a[0]), curvature1: Float(a[1]), curvature2: Float(a[2]))
            return [Double(r)]
            case "thick_lens_matrix":
            let r = try Paraxial.thickLensMatrix(curvature1: Float(a[0]), curvature2: Float(a[1]), thickness: Float(a[2]), lensIndex: Float(a[3]), mediumIndex: Float(a[4]))
            return r.flat
            case "thick_lens_focal_length":
            let r = try Paraxial.thickLensFocalLength(curvature1: Float(a[0]), curvature2: Float(a[1]), thickness: Float(a[2]), lensIndex: Float(a[3]), mediumIndex: Float(a[4]))
            return [Double(r)]
            case "thin_lens_image":
            let r = try Paraxial.thinLensImage(focalLength: Float(a[0]), objectDistance: Float(a[1]))
            return r.flat
            case "cardinal_points":
            let r = try Paraxial.cardinalPoints(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])), indexIn: Float(a[4]), indexOut: Float(a[5]))
            return r.flat
            case "surface_seidel":
            let r = try Paraxial.surfaceSeidel(curvature: Float(a[0]), indexBefore: Float(a[1]), indexAfter: Float(a[2]), marginal: RayF32(height: Float(a[3]), slope: Float(a[4])), chief: RayF32(height: Float(a[5]), slope: Float(a[6])))
            return r.flat
            case "grin_medium":
            let r = try Paraxial.grinMedium(length: Float(a[0]), gradient: Float(a[1]))
            return r.flat
            case "real_refract":
            let r = try Paraxial.realRefract(curvature: Float(a[0]), indexBefore: Float(a[1]), indexAfter: Float(a[2]), ray: RayF32(height: Float(a[3]), slope: Float(a[4])))
            return r.flat
            case "real_transfer":
            let r = try Paraxial.realTransfer(distance: Float(a[0]), ray: RayF32(height: Float(a[1]), slope: Float(a[2])))
            return r.flat
            case "abbe_number":
            let r = try Paraxial.abbeNumber(indexD: Float(a[0]), indexF: Float(a[1]), indexC: Float(a[2]))
            return [Double(r)]
            case "partial_dispersion":
            let r = try Paraxial.partialDispersion(indexShort: Float(a[0]), indexLong: Float(a[1]), indexF: Float(a[2]), indexC: Float(a[3]))
            return [Double(r)]
            case "axial_colour":
            let r = try Paraxial.axialColour(focalLength: Float(a[0]), abbe: Float(a[1]))
            return [Double(r)]
            case "secondary_spectrum":
            let r = try Paraxial.secondarySpectrum(focalLength: Float(a[0]), partial1: Float(a[1]), abbe1: Float(a[2]), partial2: Float(a[3]), abbe2: Float(a[4]))
            return [Double(r)]
            case "stop_shift_seidel":
            let r = try Paraxial.stopShiftSeidel(sums: SeidelSumsF32(spherical: Float(a[0]), coma: Float(a[1]), astigmatism: Float(a[2]), petzval: Float(a[3]), distortion: Float(a[4])), e: Float(a[5]))
            return r.flat
            case "thin_lens_seidel":
            let r = try Paraxial.thinLensSeidel(power: Float(a[0]), lensIndex: Float(a[1]), shape: Float(a[2]), position: Float(a[3]), height: Float(a[4]), lagrange: Float(a[5]))
            return r.flat
            case "best_form_shape":
            let r = try Paraxial.bestFormShape(lensIndex: Float(a[0]), position: Float(a[1]))
            return [Double(r)]
            case "mode_overlap":
            let r = try Paraxial.modeOverlap(q1: ComplexF32(re: Float(a[0]), im: Float(a[1])), q2: ComplexF32(re: Float(a[2]), im: Float(a[3])))
            return [Double(r)]
            case "system_image":
            let r = try Paraxial.systemImage(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])), objectDistance: Float(a[4]))
            return r.flat
            case "matrix_from_cardinal":
            let r = try Paraxial.matrixFromCardinal(power: Float(a[0]), frontPrincipalPoint: Float(a[1]), backPrincipalPoint: Float(a[2]), indexIn: Float(a[3]), indexOut: Float(a[4]))
            return r.flat
            case "round_trip_stability":
            let r = try Paraxial.roundTripStability(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])))
            return [Double(r)]
            case "round_trip_q":
            let r = try Paraxial.roundTripQ(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])))
            return r.flat
            case "round_trip_gouy":
            let r = try Paraxial.roundTripGouy(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])))
            return [Double(r)]
            case "rayleigh_range_m2":
            let r = try Paraxial.rayleighRangeM2(waistRadius: Float(a[0]), wavelength: Float(a[1]), index: Float(a[2]), m2: Float(a[3]))
            return [Double(r)]
            case "divergence_half_angle_m2":
            let r = try Paraxial.divergenceHalfAngleM2(waistRadius: Float(a[0]), wavelength: Float(a[1]), index: Float(a[2]), m2: Float(a[3]))
            return [Double(r)]
            case "gouy_phase_hermite_gauss":
            let r = try Paraxial.gouyPhaseHermiteGauss(rayleighRange: Float(a[0]), z: Float(a[1]), m: UInt32(a[2]), n: UInt32(a[3]))
            return [Double(r)]
            case "gouy_phase_laguerre_gauss":
            let r = try Paraxial.gouyPhaseLaguerreGauss(rayleighRange: Float(a[0]), z: Float(a[1]), p: UInt32(a[2]), l: Int32(a[3]))
            return [Double(r)]
            case "matrix_power":
            let r = try Paraxial.matrixPower(m: RayMatrixF32(a: Float(a[0]), b: Float(a[1]), c: Float(a[2]), d: Float(a[3])), n: UInt32(a[4]))
            return r.flat
            case "hermite_gauss_amplitude":
            let r = try Paraxial.hermiteGaussAmplitude(l: UInt32(a[0]), m: UInt32(a[1]), x: Float(a[2]), y: Float(a[3]), z: Float(a[4]), waistRadius: Float(a[5]), wavelength: Float(a[6]), index: Float(a[7]))
            return r.flat
            case "hermite_gauss_intensity":
            let r = try Paraxial.hermiteGaussIntensity(l: UInt32(a[0]), m: UInt32(a[1]), x: Float(a[2]), y: Float(a[3]), z: Float(a[4]), waistRadius: Float(a[5]), wavelength: Float(a[6]), index: Float(a[7]))
            return [Double(r)]
            case "laguerre_gauss_amplitude":
            let r = try Paraxial.laguerreGaussAmplitude(p: UInt32(a[0]), l: Int32(a[1]), r: Float(a[2]), phi: Float(a[3]), z: Float(a[4]), waistRadius: Float(a[5]), wavelength: Float(a[6]), index: Float(a[7]))
            return r.flat
            case "laguerre_gauss_intensity":
            let r = try Paraxial.laguerreGaussIntensity(p: UInt32(a[0]), l: Int32(a[1]), r: Float(a[2]), phi: Float(a[3]), z: Float(a[4]), waistRadius: Float(a[5]), wavelength: Float(a[6]), index: Float(a[7]))
            return [Double(r)]
            case "elliptical_gauss_amplitude":
            let r = try Paraxial.ellipticalGaussAmplitude(x: Float(a[0]), y: Float(a[1]), z: Float(a[2]), waistX: Float(a[3]), waistY: Float(a[4]), z0X: Float(a[5]), z0Y: Float(a[6]), wavelength: Float(a[7]), index: Float(a[8]))
            return r.flat
            case "mirror_spot_radii":
            let r = try Paraxial.mirrorSpotRadii(length: Float(a[0]), curvature1: Float(a[1]), curvature2: Float(a[2]), wavelength: Float(a[3]))
            return [Double(r.mirror1)] + [Double(r.mirror2)]
            case "mode_matching_distances":
            let r = try Paraxial.modeMatchingDistances(waistIn: Float(a[0]), waistOut: Float(a[1]), focalLength: Float(a[2]), wavelength: Float(a[3]), index: Float(a[4]))
            return [Double(r.distanceIn)] + [Double(r.distanceOut)]
            case "achromat_powers":
            let r = try Paraxial.achromatPowers(power: Float(a[0]), abbe1: Float(a[1]), abbe2: Float(a[2]))
            return [Double(r.power1)] + [Double(r.power2)]
            case "system_seidel":
            let n = (a.count - 4) / 3
            let cs = a[0..<n].map { Float($0) }
            let ix = a[n...(2 * n)].map { Float($0) }
            let gp = a[(2 * n + 1)..<(3 * n)].map { Float($0) }
            let m = a.count - 4
            let r1 = RayF32(height: Float(a[m]), slope: Float(a[m + 1]))
            let r2 = RayF32(height: Float(a[m + 2]), slope: Float(a[m + 3]))
            let r = try Paraxial.systemSeidel(curvatures: cs, indices: ix, gaps: gp, marginal: r1, chief: r2)
            return r.flat
            case "system_matrix":
            let els = stride(from: 0, to: a.count, by: 4).map { k in
                RayMatrixF32(a: Float(a[k]), b: Float(a[k + 1]), c: Float(a[k + 2]), d: Float(a[k + 3]))
            }
            let r = try Paraxial.systemMatrix(elements: els)
            return r.flat
            default: return nil
            }
        }
    return nil
}
