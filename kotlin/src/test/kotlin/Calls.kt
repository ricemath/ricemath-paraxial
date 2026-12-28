// DO NOT EDIT. This file is made by tools/gen_kotlin.py.
// Change the Java source or the generator, then run the generator again.
package com.ricemath.paraxial.kotlin

/** Calls each function of the Kotlin package with a flat array of numbers. */
object Calls {
    /** The result field names of each function. */
    val FIELDS: Map<String, List<String>> = mapOf(
    "propagation" to listOf("a", "b", "c", "d"),
    "thin_lens" to listOf("a", "b", "c", "d"),
    "curved_mirror" to listOf("a", "b", "c", "d"),
    "curved_interface" to listOf("a", "b", "c", "d"),
    "compose" to listOf("a", "b", "c", "d"),
    "trace_ray" to listOf("height", "slope"),
    "determinant" to listOf("-"),
    "rayleigh_range" to listOf("-"),
    "beam_radius" to listOf("-"),
    "wavefront_curvature" to listOf("-"),
    "gouy_phase" to listOf("-"),
    "divergence_half_angle" to listOf("-"),
    "waist_from_beam" to listOf("radius", "position"),
    "transform_q" to listOf("re", "im"),
    "waist_after_system" to listOf("radius", "position"),
    "g_parameter" to listOf("-"),
    "cavity_waist" to listOf("radius", "position"),
    "gouy_phase_one_pass" to listOf("-"),
    "thick_lens_matrix" to listOf("a", "b", "c", "d"),
    "thick_lens_focal_length" to listOf("-"),
    "thin_lens_image" to listOf("distance", "magnification"),
    "cardinal_points" to listOf("power", "front_focal_point", "back_focal_point", "front_principal_point", "back_principal_point", "front_nodal_point", "back_nodal_point"),
    "surface_seidel" to listOf("spherical", "coma", "astigmatism", "petzval", "distortion"),
    "grin_medium" to listOf("a", "b", "c", "d"),
    "real_refract" to listOf("height", "slope"),
    "real_transfer" to listOf("height", "slope"),
    "abbe_number" to listOf("-"),
    "partial_dispersion" to listOf("-"),
    "axial_colour" to listOf("-"),
    "secondary_spectrum" to listOf("-"),
    "stop_shift_seidel" to listOf("spherical", "coma", "astigmatism", "petzval", "distortion"),
    "thin_lens_seidel" to listOf("spherical", "coma", "astigmatism", "petzval", "distortion"),
    "best_form_shape" to listOf("-"),
    "mode_overlap" to listOf("-"),
    "system_image" to listOf("distance", "magnification"),
    "matrix_from_cardinal" to listOf("a", "b", "c", "d"),
    "round_trip_stability" to listOf("-"),
    "round_trip_q" to listOf("re", "im"),
    "round_trip_gouy" to listOf("-"),
    "rayleigh_range_m2" to listOf("-"),
    "divergence_half_angle_m2" to listOf("-"),
    "gouy_phase_hermite_gauss" to listOf("-"),
    "gouy_phase_laguerre_gauss" to listOf("-"),
    "matrix_power" to listOf("a", "b", "c", "d"),
    "mirror_spot_radii" to listOf("mirror_1", "mirror_2"),
    "mode_matching_distances" to listOf("distance_in", "distance_out"),
    "achromat_powers" to listOf("power_1", "power_2"),
    "system_seidel" to listOf("spherical", "coma", "astigmatism", "petzval", "distortion"),
    "system_matrix" to listOf("a", "b", "c", "d"),
    "hermite_gauss_amplitude" to listOf("re", "im"),
    "hermite_gauss_intensity" to listOf("-"),
    "laguerre_gauss_amplitude" to listOf("re", "im"),
    "laguerre_gauss_intensity" to listOf("-"),
    "elliptical_gauss_amplitude" to listOf("re", "im"),
    )

    /** Calls a function in double width. */
    fun call64(name: String, a: DoubleArray): DoubleArray = when (name) {
        "propagation" -> {
            val r = Paraxial.propagation(a[0])
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "thin_lens" -> {
            val r = Paraxial.thinLens(a[0])
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "curved_mirror" -> {
            val r = Paraxial.curvedMirror(a[0])
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "curved_interface" -> {
            val r = Paraxial.curvedInterface(a[0], a[1], a[2])
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "compose" -> {
            val r = Paraxial.compose(RayMatrix(a[0], a[1], a[2], a[3]), RayMatrix(a[4], a[5], a[6], a[7]))
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "trace_ray" -> {
            val r = Paraxial.traceRay(RayMatrix(a[0], a[1], a[2], a[3]), Ray(a[4], a[5]))
            doubleArrayOf(r.height().toDouble(), r.slope().toDouble())
        }
        "determinant" -> {
            val r = Paraxial.determinant(RayMatrix(a[0], a[1], a[2], a[3]))
            doubleArrayOf(r.toDouble())
        }
        "rayleigh_range" -> {
            val r = Paraxial.rayleighRange(a[0], a[1], a[2])
            doubleArrayOf(r.toDouble())
        }
        "beam_radius" -> {
            val r = Paraxial.beamRadius(a[0], a[1], a[2])
            doubleArrayOf(r.toDouble())
        }
        "wavefront_curvature" -> {
            val r = Paraxial.wavefrontCurvature(a[0], a[1])
            doubleArrayOf(r.toDouble())
        }
        "gouy_phase" -> {
            val r = Paraxial.gouyPhase(a[0], a[1])
            doubleArrayOf(r.toDouble())
        }
        "divergence_half_angle" -> {
            val r = Paraxial.divergenceHalfAngle(a[0], a[1], a[2])
            doubleArrayOf(r.toDouble())
        }
        "waist_from_beam" -> {
            val r = Paraxial.waistFromBeam(a[0], a[1], a[2], a[3])
            doubleArrayOf(r.radius().toDouble(), r.position().toDouble())
        }
        "transform_q" -> {
            val r = Paraxial.transformQ(RayMatrix(a[0], a[1], a[2], a[3]), Complex(a[4], a[5]))
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        "waist_after_system" -> {
            val r = Paraxial.waistAfterSystem(RayMatrix(a[0], a[1], a[2], a[3]), Waist(a[4], a[5]), a[6], a[7], a[8])
            doubleArrayOf(r.radius().toDouble(), r.position().toDouble())
        }
        "g_parameter" -> {
            val r = Paraxial.gParameter(a[0], a[1])
            doubleArrayOf(r.toDouble())
        }
        "cavity_waist" -> {
            val r = Paraxial.cavityWaist(a[0], a[1], a[2], a[3])
            doubleArrayOf(r.radius().toDouble(), r.position().toDouble())
        }
        "gouy_phase_one_pass" -> {
            val r = Paraxial.gouyPhaseOnePass(a[0], a[1], a[2])
            doubleArrayOf(r.toDouble())
        }
        "thick_lens_matrix" -> {
            val r = Paraxial.thickLensMatrix(a[0], a[1], a[2], a[3], a[4])
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "thick_lens_focal_length" -> {
            val r = Paraxial.thickLensFocalLength(a[0], a[1], a[2], a[3], a[4])
            doubleArrayOf(r.toDouble())
        }
        "thin_lens_image" -> {
            val r = Paraxial.thinLensImage(a[0], a[1])
            doubleArrayOf(r.distance().toDouble(), r.magnification().toDouble())
        }
        "cardinal_points" -> {
            val r = Paraxial.cardinalPoints(RayMatrix(a[0], a[1], a[2], a[3]), a[4], a[5])
            doubleArrayOf(r.power().toDouble(), r.frontFocalPoint().toDouble(), r.backFocalPoint().toDouble(), r.frontPrincipalPoint().toDouble(), r.backPrincipalPoint().toDouble(), r.frontNodalPoint().toDouble(), r.backNodalPoint().toDouble())
        }
        "surface_seidel" -> {
            val r = Paraxial.surfaceSeidel(a[0], a[1], a[2], Ray(a[3], a[4]), Ray(a[5], a[6]))
            doubleArrayOf(r.spherical().toDouble(), r.coma().toDouble(), r.astigmatism().toDouble(), r.petzval().toDouble(), r.distortion().toDouble())
        }
        "grin_medium" -> {
            val r = Paraxial.grinMedium(a[0], a[1])
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "real_refract" -> {
            val r = Paraxial.realRefract(a[0], a[1], a[2], Ray(a[3], a[4]))
            doubleArrayOf(r.height().toDouble(), r.slope().toDouble())
        }
        "real_transfer" -> {
            val r = Paraxial.realTransfer(a[0], Ray(a[1], a[2]))
            doubleArrayOf(r.height().toDouble(), r.slope().toDouble())
        }
        "abbe_number" -> {
            val r = Paraxial.abbeNumber(a[0], a[1], a[2])
            doubleArrayOf(r.toDouble())
        }
        "partial_dispersion" -> {
            val r = Paraxial.partialDispersion(a[0], a[1], a[2], a[3])
            doubleArrayOf(r.toDouble())
        }
        "axial_colour" -> {
            val r = Paraxial.axialColour(a[0], a[1])
            doubleArrayOf(r.toDouble())
        }
        "secondary_spectrum" -> {
            val r = Paraxial.secondarySpectrum(a[0], a[1], a[2], a[3], a[4])
            doubleArrayOf(r.toDouble())
        }
        "stop_shift_seidel" -> {
            val r = Paraxial.stopShiftSeidel(SeidelSums(a[0], a[1], a[2], a[3], a[4]), a[5])
            doubleArrayOf(r.spherical().toDouble(), r.coma().toDouble(), r.astigmatism().toDouble(), r.petzval().toDouble(), r.distortion().toDouble())
        }
        "thin_lens_seidel" -> {
            val r = Paraxial.thinLensSeidel(a[0], a[1], a[2], a[3], a[4], a[5])
            doubleArrayOf(r.spherical().toDouble(), r.coma().toDouble(), r.astigmatism().toDouble(), r.petzval().toDouble(), r.distortion().toDouble())
        }
        "best_form_shape" -> {
            val r = Paraxial.bestFormShape(a[0], a[1])
            doubleArrayOf(r.toDouble())
        }
        "mode_overlap" -> {
            val r = Paraxial.modeOverlap(Complex(a[0], a[1]), Complex(a[2], a[3]))
            doubleArrayOf(r.toDouble())
        }
        "system_image" -> {
            val r = Paraxial.systemImage(RayMatrix(a[0], a[1], a[2], a[3]), a[4])
            doubleArrayOf(r.distance().toDouble(), r.magnification().toDouble())
        }
        "matrix_from_cardinal" -> {
            val r = Paraxial.matrixFromCardinal(a[0], a[1], a[2], a[3], a[4])
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "round_trip_stability" -> {
            val r = Paraxial.roundTripStability(RayMatrix(a[0], a[1], a[2], a[3]))
            doubleArrayOf(r.toDouble())
        }
        "round_trip_q" -> {
            val r = Paraxial.roundTripQ(RayMatrix(a[0], a[1], a[2], a[3]))
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        "round_trip_gouy" -> {
            val r = Paraxial.roundTripGouy(RayMatrix(a[0], a[1], a[2], a[3]))
            doubleArrayOf(r.toDouble())
        }
        "rayleigh_range_m2" -> {
            val r = Paraxial.rayleighRangeM2(a[0], a[1], a[2], a[3])
            doubleArrayOf(r.toDouble())
        }
        "divergence_half_angle_m2" -> {
            val r = Paraxial.divergenceHalfAngleM2(a[0], a[1], a[2], a[3])
            doubleArrayOf(r.toDouble())
        }
        "gouy_phase_hermite_gauss" -> {
            val r = Paraxial.gouyPhaseHermiteGauss(a[0], a[1], a[2].toInt(), a[3].toInt())
            doubleArrayOf(r.toDouble())
        }
        "gouy_phase_laguerre_gauss" -> {
            val r = Paraxial.gouyPhaseLaguerreGauss(a[0], a[1], a[2].toInt(), a[3].toInt())
            doubleArrayOf(r.toDouble())
        }
        "matrix_power" -> {
            val r = Paraxial.matrixPower(RayMatrix(a[0], a[1], a[2], a[3]), a[4].toInt())
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "mirror_spot_radii" -> {
            val r = Paraxial.mirrorSpotRadii(a[0], a[1], a[2], a[3])
            doubleArrayOf(r.mirror1().toDouble(), r.mirror2().toDouble())
        }
        "mode_matching_distances" -> {
            val r = Paraxial.modeMatchingDistances(a[0], a[1], a[2], a[3], a[4])
            doubleArrayOf(r.distanceIn().toDouble(), r.distanceOut().toDouble())
        }
        "achromat_powers" -> {
            val r = Paraxial.achromatPowers(a[0], a[1], a[2])
            doubleArrayOf(r.power1().toDouble(), r.power2().toDouble())
        }
        "system_seidel" -> {
        val n = (a.size - 4) / 3
        val cs = DoubleArray(n) { a[it] }
        val ix = DoubleArray(n + 1) { a[n + it] }
        val gp = DoubleArray(n - 1) { a[2 * n + 1 + it] }
        val r = Paraxial.systemSeidel(cs, ix, gp, Ray(a[a.size - 4], a[a.size - 3]), Ray(a[a.size - 2], a[a.size - 1]))
        doubleArrayOf(r.spherical().toDouble(), r.coma().toDouble(), r.astigmatism().toDouble(), r.petzval().toDouble(), r.distortion().toDouble())
        }
        "system_matrix" -> {
        val r = Paraxial.systemMatrix(Array(a.size / 4) { k -> RayMatrix(a[4 * k], a[4 * k + 1], a[4 * k + 2], a[4 * k + 3]) })
        doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "hermite_gauss_amplitude" -> {
            val r = Paraxial.hermiteGaussAmplitude(a[0].toInt(), a[1].toInt(), a[2], a[3], a[4], a[5], a[6], a[7])
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        "hermite_gauss_intensity" -> {
            val r = Paraxial.hermiteGaussIntensity(a[0].toInt(), a[1].toInt(), a[2], a[3], a[4], a[5], a[6], a[7])
            doubleArrayOf(r.toDouble())
        }
        "laguerre_gauss_amplitude" -> {
            val r = Paraxial.laguerreGaussAmplitude(a[0].toInt(), a[1].toInt(), a[2], a[3], a[4], a[5], a[6], a[7])
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        "laguerre_gauss_intensity" -> {
            val r = Paraxial.laguerreGaussIntensity(a[0].toInt(), a[1].toInt(), a[2], a[3], a[4], a[5], a[6], a[7])
            doubleArrayOf(r.toDouble())
        }
        "elliptical_gauss_amplitude" -> {
            val r = Paraxial.ellipticalGaussAmplitude(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8])
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        else -> throw IllegalArgumentException("no function " + name)
    }

    /** Calls a function in single width. */
    fun call32(name: String, a: DoubleArray): DoubleArray = when (name) {
        "propagation" -> {
            val r = Paraxial.propagation(a[0].toFloat())
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "thin_lens" -> {
            val r = Paraxial.thinLens(a[0].toFloat())
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "curved_mirror" -> {
            val r = Paraxial.curvedMirror(a[0].toFloat())
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "curved_interface" -> {
            val r = Paraxial.curvedInterface(a[0].toFloat(), a[1].toFloat(), a[2].toFloat())
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "compose" -> {
            val r = Paraxial.compose(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()), RayMatrixF32(a[4].toFloat(), a[5].toFloat(), a[6].toFloat(), a[7].toFloat()))
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "trace_ray" -> {
            val r = Paraxial.traceRay(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()), RayF32(a[4].toFloat(), a[5].toFloat()))
            doubleArrayOf(r.height().toDouble(), r.slope().toDouble())
        }
        "determinant" -> {
            val r = Paraxial.determinant(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()))
            doubleArrayOf(r.toDouble())
        }
        "rayleigh_range" -> {
            val r = Paraxial.rayleighRange(a[0].toFloat(), a[1].toFloat(), a[2].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "beam_radius" -> {
            val r = Paraxial.beamRadius(a[0].toFloat(), a[1].toFloat(), a[2].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "wavefront_curvature" -> {
            val r = Paraxial.wavefrontCurvature(a[0].toFloat(), a[1].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "gouy_phase" -> {
            val r = Paraxial.gouyPhase(a[0].toFloat(), a[1].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "divergence_half_angle" -> {
            val r = Paraxial.divergenceHalfAngle(a[0].toFloat(), a[1].toFloat(), a[2].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "waist_from_beam" -> {
            val r = Paraxial.waistFromBeam(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat())
            doubleArrayOf(r.radius().toDouble(), r.position().toDouble())
        }
        "transform_q" -> {
            val r = Paraxial.transformQ(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()), ComplexF32(a[4].toFloat(), a[5].toFloat()))
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        "waist_after_system" -> {
            val r = Paraxial.waistAfterSystem(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()), WaistF32(a[4].toFloat(), a[5].toFloat()), a[6].toFloat(), a[7].toFloat(), a[8].toFloat())
            doubleArrayOf(r.radius().toDouble(), r.position().toDouble())
        }
        "g_parameter" -> {
            val r = Paraxial.gParameter(a[0].toFloat(), a[1].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "cavity_waist" -> {
            val r = Paraxial.cavityWaist(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat())
            doubleArrayOf(r.radius().toDouble(), r.position().toDouble())
        }
        "gouy_phase_one_pass" -> {
            val r = Paraxial.gouyPhaseOnePass(a[0].toFloat(), a[1].toFloat(), a[2].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "thick_lens_matrix" -> {
            val r = Paraxial.thickLensMatrix(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat())
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "thick_lens_focal_length" -> {
            val r = Paraxial.thickLensFocalLength(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "thin_lens_image" -> {
            val r = Paraxial.thinLensImage(a[0].toFloat(), a[1].toFloat())
            doubleArrayOf(r.distance().toDouble(), r.magnification().toDouble())
        }
        "cardinal_points" -> {
            val r = Paraxial.cardinalPoints(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()), a[4].toFloat(), a[5].toFloat())
            doubleArrayOf(r.power().toDouble(), r.frontFocalPoint().toDouble(), r.backFocalPoint().toDouble(), r.frontPrincipalPoint().toDouble(), r.backPrincipalPoint().toDouble(), r.frontNodalPoint().toDouble(), r.backNodalPoint().toDouble())
        }
        "surface_seidel" -> {
            val r = Paraxial.surfaceSeidel(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), RayF32(a[3].toFloat(), a[4].toFloat()), RayF32(a[5].toFloat(), a[6].toFloat()))
            doubleArrayOf(r.spherical().toDouble(), r.coma().toDouble(), r.astigmatism().toDouble(), r.petzval().toDouble(), r.distortion().toDouble())
        }
        "grin_medium" -> {
            val r = Paraxial.grinMedium(a[0].toFloat(), a[1].toFloat())
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "real_refract" -> {
            val r = Paraxial.realRefract(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), RayF32(a[3].toFloat(), a[4].toFloat()))
            doubleArrayOf(r.height().toDouble(), r.slope().toDouble())
        }
        "real_transfer" -> {
            val r = Paraxial.realTransfer(a[0].toFloat(), RayF32(a[1].toFloat(), a[2].toFloat()))
            doubleArrayOf(r.height().toDouble(), r.slope().toDouble())
        }
        "abbe_number" -> {
            val r = Paraxial.abbeNumber(a[0].toFloat(), a[1].toFloat(), a[2].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "partial_dispersion" -> {
            val r = Paraxial.partialDispersion(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "axial_colour" -> {
            val r = Paraxial.axialColour(a[0].toFloat(), a[1].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "secondary_spectrum" -> {
            val r = Paraxial.secondarySpectrum(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "stop_shift_seidel" -> {
            val r = Paraxial.stopShiftSeidel(SeidelSumsF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat()), a[5].toFloat())
            doubleArrayOf(r.spherical().toDouble(), r.coma().toDouble(), r.astigmatism().toDouble(), r.petzval().toDouble(), r.distortion().toDouble())
        }
        "thin_lens_seidel" -> {
            val r = Paraxial.thinLensSeidel(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat(), a[5].toFloat())
            doubleArrayOf(r.spherical().toDouble(), r.coma().toDouble(), r.astigmatism().toDouble(), r.petzval().toDouble(), r.distortion().toDouble())
        }
        "best_form_shape" -> {
            val r = Paraxial.bestFormShape(a[0].toFloat(), a[1].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "mode_overlap" -> {
            val r = Paraxial.modeOverlap(ComplexF32(a[0].toFloat(), a[1].toFloat()), ComplexF32(a[2].toFloat(), a[3].toFloat()))
            doubleArrayOf(r.toDouble())
        }
        "system_image" -> {
            val r = Paraxial.systemImage(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()), a[4].toFloat())
            doubleArrayOf(r.distance().toDouble(), r.magnification().toDouble())
        }
        "matrix_from_cardinal" -> {
            val r = Paraxial.matrixFromCardinal(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat())
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "round_trip_stability" -> {
            val r = Paraxial.roundTripStability(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()))
            doubleArrayOf(r.toDouble())
        }
        "round_trip_q" -> {
            val r = Paraxial.roundTripQ(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()))
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        "round_trip_gouy" -> {
            val r = Paraxial.roundTripGouy(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()))
            doubleArrayOf(r.toDouble())
        }
        "rayleigh_range_m2" -> {
            val r = Paraxial.rayleighRangeM2(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "divergence_half_angle_m2" -> {
            val r = Paraxial.divergenceHalfAngleM2(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "gouy_phase_hermite_gauss" -> {
            val r = Paraxial.gouyPhaseHermiteGauss(a[0].toFloat(), a[1].toFloat(), a[2].toInt(), a[3].toInt())
            doubleArrayOf(r.toDouble())
        }
        "gouy_phase_laguerre_gauss" -> {
            val r = Paraxial.gouyPhaseLaguerreGauss(a[0].toFloat(), a[1].toFloat(), a[2].toInt(), a[3].toInt())
            doubleArrayOf(r.toDouble())
        }
        "matrix_power" -> {
            val r = Paraxial.matrixPower(RayMatrixF32(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()), a[4].toInt())
            doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "mirror_spot_radii" -> {
            val r = Paraxial.mirrorSpotRadii(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat())
            doubleArrayOf(r.mirror1().toDouble(), r.mirror2().toDouble())
        }
        "mode_matching_distances" -> {
            val r = Paraxial.modeMatchingDistances(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat())
            doubleArrayOf(r.distanceIn().toDouble(), r.distanceOut().toDouble())
        }
        "achromat_powers" -> {
            val r = Paraxial.achromatPowers(a[0].toFloat(), a[1].toFloat(), a[2].toFloat())
            doubleArrayOf(r.power1().toDouble(), r.power2().toDouble())
        }
        "system_seidel" -> {
        val n = (a.size - 4) / 3
        val cs = FloatArray(n) { a[it].toFloat() }
        val ix = FloatArray(n + 1) { a[n + it].toFloat() }
        val gp = FloatArray(n - 1) { a[2 * n + 1 + it].toFloat() }
        val r = Paraxial.systemSeidel(cs, ix, gp, RayF32(a[a.size - 4].toFloat(), a[a.size - 3].toFloat()), RayF32(a[a.size - 2].toFloat(), a[a.size - 1].toFloat()))
        doubleArrayOf(r.spherical().toDouble(), r.coma().toDouble(), r.astigmatism().toDouble(), r.petzval().toDouble(), r.distortion().toDouble())
        }
        "system_matrix" -> {
        val r = Paraxial.systemMatrix(Array(a.size / 4) { k -> RayMatrixF32(a[4 * k].toFloat(), a[4 * k + 1].toFloat(), a[4 * k + 2].toFloat(), a[4 * k + 3].toFloat()) })
        doubleArrayOf(r.a().toDouble(), r.b().toDouble(), r.c().toDouble(), r.d().toDouble())
        }
        "hermite_gauss_amplitude" -> {
            val r = Paraxial.hermiteGaussAmplitude(a[0].toInt(), a[1].toInt(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat(), a[5].toFloat(), a[6].toFloat(), a[7].toFloat())
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        "hermite_gauss_intensity" -> {
            val r = Paraxial.hermiteGaussIntensity(a[0].toInt(), a[1].toInt(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat(), a[5].toFloat(), a[6].toFloat(), a[7].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "laguerre_gauss_amplitude" -> {
            val r = Paraxial.laguerreGaussAmplitude(a[0].toInt(), a[1].toInt(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat(), a[5].toFloat(), a[6].toFloat(), a[7].toFloat())
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        "laguerre_gauss_intensity" -> {
            val r = Paraxial.laguerreGaussIntensity(a[0].toInt(), a[1].toInt(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat(), a[5].toFloat(), a[6].toFloat(), a[7].toFloat())
            doubleArrayOf(r.toDouble())
        }
        "elliptical_gauss_amplitude" -> {
            val r = Paraxial.ellipticalGaussAmplitude(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat(), a[5].toFloat(), a[6].toFloat(), a[7].toFloat(), a[8].toFloat())
            doubleArrayOf(r.re().toDouble(), r.im().toDouble())
        }
        else -> throw IllegalArgumentException("no function " + name)
    }

    /** Calls a function in the width that `single` names. */
    fun call(name: String, a: DoubleArray, single: Boolean): DoubleArray =
        if (single) call32(name, a) else call64(name, a)
}
