package com.ricemath.paraxial;
/** Methods for numbers with an uncertainty. Made by tools/java/gen_uncertain.py. */
public final class ParaxialUncertain {
    private ParaxialUncertain() {
    }
    /**
     * Calls the C function rm_paraxial_propagation_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated propagationPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("propagation", new String[] {"distance"}, new String[] {"a", "b", "c", "d"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_thin_lens_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thinLensPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("thin_lens", new String[] {"focal_length"}, new String[] {"a", "b", "c", "d"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_curved_mirror_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated curvedMirrorPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("curved_mirror", new String[] {"curvature"}, new String[] {"a", "b", "c", "d"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_curved_interface_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated curvedInterfacePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("curved_interface", new String[] {"curvature", "index_before", "index_after"}, new String[] {"a", "b", "c", "d"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_grin_medium_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated grinMediumPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("grin_medium", new String[] {"length", "gradient"}, new String[] {"a", "b", "c", "d"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_real_transfer_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated realTransferPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("real_transfer", new String[] {"distance", "ray.height", "ray.slope"}, new String[] {"height", "slope"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_real_refract_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated realRefractPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("real_refract", new String[] {"curvature", "index_before", "index_after", "ray.height", "ray.slope"}, new String[] {"height", "slope"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_rayleigh_range_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated rayleighRangePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("rayleigh_range", new String[] {"waist_radius", "wavelength", "index"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_beam_radius_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated beamRadiusPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("beam_radius", new String[] {"waist_radius", "rayleigh_range", "z"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_wavefront_curvature_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated wavefrontCurvaturePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("wavefront_curvature", new String[] {"rayleigh_range", "z"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_gouy_phase_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gouyPhasePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("gouy_phase", new String[] {"rayleigh_range", "z"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_divergence_half_angle_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated divergenceHalfAnglePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("divergence_half_angle", new String[] {"waist_radius", "wavelength", "index"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_waist_from_beam_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated waistFromBeamPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("waist_from_beam", new String[] {"beam_radius", "curvature", "wavelength", "index"}, new String[] {"radius", "position"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_rayleigh_range_m2_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated rayleighRangeM2Propagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("rayleigh_range_m2", new String[] {"waist_radius", "wavelength", "index", "m2"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_divergence_half_angle_m2_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated divergenceHalfAngleM2Propagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("divergence_half_angle_m2", new String[] {"waist_radius", "wavelength", "index", "m2"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_gouy_phase_hermite_gauss_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @param m an exact integer input
     * @param n an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gouyPhaseHermiteGaussPropagate(double[] values, double[] stdDevs, double[][] correlation, int m, int n) {
        return Propagator.run("gouy_phase_hermite_gauss", new String[] {"rayleigh_range", "z"}, new String[] {"value"},
                values, stdDevs, correlation, m, n);
    }
    /**
     * Calls the C function rm_paraxial_gouy_phase_laguerre_gauss_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @param p an exact integer input
     * @param l an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gouyPhaseLaguerreGaussPropagate(double[] values, double[] stdDevs, double[][] correlation, int p, int l) {
        return Propagator.run("gouy_phase_laguerre_gauss", new String[] {"rayleigh_range", "z"}, new String[] {"value"},
                values, stdDevs, correlation, p, l);
    }
    /**
     * Calls the C function rm_paraxial_waist_after_system_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated waistAfterSystemPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("waist_after_system", new String[] {"m.a", "m.b", "m.c", "m.d", "waist.radius", "waist.position", "wavelength", "index_in", "index_out"}, new String[] {"radius", "position"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_mode_matching_distances_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated modeMatchingDistancesPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("mode_matching_distances", new String[] {"waist_in", "waist_out", "focal_length", "wavelength", "index"}, new String[] {"distance_in", "distance_out"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_system_image_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated systemImagePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("system_image", new String[] {"m.a", "m.b", "m.c", "m.d", "object_distance"}, new String[] {"distance", "magnification"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_cardinal_points_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated cardinalPointsPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("cardinal_points", new String[] {"m.a", "m.b", "m.c", "m.d", "index_in", "index_out"}, new String[] {"power", "front_focal_point", "back_focal_point", "front_principal_point", "back_principal_point", "front_nodal_point", "back_nodal_point"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_matrix_from_cardinal_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated matrixFromCardinalPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("matrix_from_cardinal", new String[] {"power", "front_principal_point", "back_principal_point", "index_in", "index_out"}, new String[] {"a", "b", "c", "d"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_g_parameter_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gParameterPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("g_parameter", new String[] {"length", "curvature"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_gouy_phase_one_pass_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gouyPhaseOnePassPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("gouy_phase_one_pass", new String[] {"length", "curvature_1", "curvature_2"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_cavity_waist_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated cavityWaistPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("cavity_waist", new String[] {"length", "curvature_1", "curvature_2", "wavelength"}, new String[] {"radius", "position"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_mirror_spot_radii_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated mirrorSpotRadiiPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("mirror_spot_radii", new String[] {"length", "curvature_1", "curvature_2", "wavelength"}, new String[] {"mirror_1", "mirror_2"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_thick_lens_matrix_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thickLensMatrixPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("thick_lens_matrix", new String[] {"curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"}, new String[] {"a", "b", "c", "d"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_thick_lens_focal_length_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thickLensFocalLengthPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("thick_lens_focal_length", new String[] {"curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_thin_lens_image_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thinLensImagePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("thin_lens_image", new String[] {"focal_length", "object_distance"}, new String[] {"distance", "magnification"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_abbe_number_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated abbeNumberPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("abbe_number", new String[] {"index_d", "index_f", "index_c"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_partial_dispersion_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated partialDispersionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("partial_dispersion", new String[] {"index_short", "index_long", "index_f", "index_c"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_axial_colour_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated axialColourPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("axial_colour", new String[] {"focal_length", "abbe"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_achromat_powers_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated achromatPowersPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("achromat_powers", new String[] {"power", "abbe_1", "abbe_2"}, new String[] {"power_1", "power_2"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_secondary_spectrum_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated secondarySpectrumPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("secondary_spectrum", new String[] {"focal_length", "partial_1", "abbe_1", "partial_2", "abbe_2"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_surface_seidel_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated surfaceSeidelPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("surface_seidel", new String[] {"curvature", "index_before", "index_after", "marginal.height", "marginal.slope", "chief.height", "chief.slope"}, new String[] {"spherical", "coma", "astigmatism", "petzval", "distortion"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_stop_shift_seidel_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated stopShiftSeidelPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("stop_shift_seidel", new String[] {"sums.spherical", "sums.coma", "sums.astigmatism", "sums.petzval", "sums.distortion", "e"}, new String[] {"spherical", "coma", "astigmatism", "petzval", "distortion"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_thin_lens_seidel_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thinLensSeidelPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("thin_lens_seidel", new String[] {"power", "lens_index", "shape", "position", "height", "lagrange"}, new String[] {"spherical", "coma", "astigmatism", "petzval", "distortion"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_best_form_shape_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated bestFormShapePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("best_form_shape", new String[] {"lens_index", "position"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_compose_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated composePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("compose", new String[] {"second.a", "second.b", "second.c", "second.d", "first.a", "first.b", "first.c", "first.d"}, new String[] {"a", "b", "c", "d"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_trace_ray_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated traceRayPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("trace_ray", new String[] {"m.a", "m.b", "m.c", "m.d", "ray.height", "ray.slope"}, new String[] {"height", "slope"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_determinant_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated determinantPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("determinant", new String[] {"m.a", "m.b", "m.c", "m.d"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_matrix_power_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @param n an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated matrixPowerPropagate(double[] values, double[] stdDevs, double[][] correlation, int n) {
        return Propagator.run("matrix_power", new String[] {"m.a", "m.b", "m.c", "m.d"}, new String[] {"a", "b", "c", "d"},
                values, stdDevs, correlation, n);
    }
    /**
     * Calls the C function rm_paraxial_transform_q_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated transformQPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("transform_q", new String[] {"m.a", "m.b", "m.c", "m.d", "q.re", "q.im"}, new String[] {"re", "im"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_mode_overlap_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated modeOverlapPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("mode_overlap", new String[] {"q1.re", "q1.im", "q2.re", "q2.im"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_round_trip_q_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated roundTripQPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("round_trip_q", new String[] {"m.a", "m.b", "m.c", "m.d"}, new String[] {"re", "im"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_round_trip_gouy_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated roundTripGouyPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("round_trip_gouy", new String[] {"m.a", "m.b", "m.c", "m.d"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
    /**
     * Calls the C function rm_paraxial_round_trip_stability_propagate.
     *
     * @param values the inputs in the order of the plain call
     * @param stdDevs one standard deviation for each input
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated roundTripStabilityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagator.run("round_trip_stability", new String[] {"m.a", "m.b", "m.c", "m.d"}, new String[] {"value"},
                values, stdDevs, correlation);
    }
}
