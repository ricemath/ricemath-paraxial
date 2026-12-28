// DO NOT EDIT. This file is made by tools/gen_kotlin.py.
// Change the Java source or the generator, then run the generator again.
package com.ricemath.paraxial.kotlin

import com.ricemath.paraxial.ParaxialUncertain as JavaParaxialUncertain

/** Kotlin layer over the Java class `ParaxialUncertain`. It does no calculation. */
object ParaxialUncertain {
    /**
     * Calls the C function rm_paraxial_propagation_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun propagationPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.propagationPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_thin_lens_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thinLensPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.thinLensPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_curved_mirror_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun curvedMirrorPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.curvedMirrorPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_curved_interface_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun curvedInterfacePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.curvedInterfacePropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_grin_medium_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun grinMediumPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.grinMediumPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_real_transfer_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun realTransferPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.realTransferPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_real_refract_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun realRefractPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.realRefractPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_rayleigh_range_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun rayleighRangePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.rayleighRangePropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_beam_radius_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun beamRadiusPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.beamRadiusPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_wavefront_curvature_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun wavefrontCurvaturePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.wavefrontCurvaturePropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_gouy_phase_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gouyPhasePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.gouyPhasePropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_divergence_half_angle_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun divergenceHalfAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.divergenceHalfAnglePropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_waist_from_beam_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun waistFromBeamPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.waistFromBeamPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_rayleigh_range_m2_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun rayleighRangeM2Propagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.rayleighRangeM2Propagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_divergence_half_angle_m2_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun divergenceHalfAngleM2Propagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.divergenceHalfAngleM2Propagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_gouy_phase_hermite_gauss_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @param m an exact integer input
     * @param n an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gouyPhaseHermiteGaussPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, m: Int, n: Int): Propagated =
        JavaParaxialUncertain.gouyPhaseHermiteGaussPropagate(values, stdDevs, correlation, m, n)

    /**
     * Calls the C function rm_paraxial_gouy_phase_laguerre_gauss_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @param p an exact integer input
     * @param l an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gouyPhaseLaguerreGaussPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, p: Int, l: Int): Propagated =
        JavaParaxialUncertain.gouyPhaseLaguerreGaussPropagate(values, stdDevs, correlation, p, l)

    /**
     * Calls the C function rm_paraxial_waist_after_system_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun waistAfterSystemPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.waistAfterSystemPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_mode_matching_distances_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun modeMatchingDistancesPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.modeMatchingDistancesPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_system_image_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun systemImagePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.systemImagePropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_cardinal_points_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun cardinalPointsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.cardinalPointsPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_matrix_from_cardinal_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun matrixFromCardinalPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.matrixFromCardinalPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_g_parameter_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gParameterPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.gParameterPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_gouy_phase_one_pass_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gouyPhaseOnePassPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.gouyPhaseOnePassPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_cavity_waist_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun cavityWaistPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.cavityWaistPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_mirror_spot_radii_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun mirrorSpotRadiiPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.mirrorSpotRadiiPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_thick_lens_matrix_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thickLensMatrixPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.thickLensMatrixPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_thick_lens_focal_length_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thickLensFocalLengthPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.thickLensFocalLengthPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_thin_lens_image_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thinLensImagePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.thinLensImagePropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_abbe_number_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun abbeNumberPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.abbeNumberPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_partial_dispersion_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun partialDispersionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.partialDispersionPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_axial_colour_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun axialColourPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.axialColourPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_achromat_powers_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun achromatPowersPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.achromatPowersPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_secondary_spectrum_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun secondarySpectrumPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.secondarySpectrumPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_surface_seidel_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun surfaceSeidelPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.surfaceSeidelPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_stop_shift_seidel_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun stopShiftSeidelPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.stopShiftSeidelPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_thin_lens_seidel_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thinLensSeidelPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.thinLensSeidelPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_best_form_shape_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun bestFormShapePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.bestFormShapePropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_compose_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun composePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.composePropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_trace_ray_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun traceRayPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.traceRayPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_determinant_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun determinantPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.determinantPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_matrix_power_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @param n an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun matrixPowerPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, n: Int): Propagated =
        JavaParaxialUncertain.matrixPowerPropagate(values, stdDevs, correlation, n)

    /**
     * Calls the C function rm_paraxial_transform_q_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun transformQPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.transformQPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_mode_overlap_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun modeOverlapPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.modeOverlapPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_round_trip_q_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun roundTripQPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.roundTripQPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_round_trip_gouy_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun roundTripGouyPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.roundTripGouyPropagate(values, stdDevs, correlation)

    /**
     * Calls the C function rm_paraxial_round_trip_stability_propagate.
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun roundTripStabilityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Propagated =
        JavaParaxialUncertain.roundTripStabilityPropagate(values, stdDevs, correlation)
}
