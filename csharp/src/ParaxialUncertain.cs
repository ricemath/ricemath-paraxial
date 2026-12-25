namespace RiceMath.Paraxial;

/// <summary>Methods for numbers with an uncertainty, on spans.
/// Made by tools/csharp/gen_uncertain.py.</summary>
public static class ParaxialUncertain
{
    /// <summary>Calls <c>rm_paraxial_propagation_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated PropagationPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("propagation", "PropagationPropagate", ["distance"],
            ["a", "b", "c", "d"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_thin_lens_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated ThinLensPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("thin_lens", "ThinLensPropagate", ["focal_length"],
            ["a", "b", "c", "d"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_curved_mirror_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated CurvedMirrorPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("curved_mirror", "CurvedMirrorPropagate", ["curvature"],
            ["a", "b", "c", "d"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_curved_interface_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated CurvedInterfacePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("curved_interface", "CurvedInterfacePropagate", ["curvature", "index_before", "index_after"],
            ["a", "b", "c", "d"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_grin_medium_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated GrinMediumPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("grin_medium", "GrinMediumPropagate", ["length", "gradient"],
            ["a", "b", "c", "d"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_real_transfer_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated RealTransferPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("real_transfer", "RealTransferPropagate", ["distance", "ray.height", "ray.slope"],
            ["height", "slope"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_real_refract_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated RealRefractPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("real_refract", "RealRefractPropagate", ["curvature", "index_before", "index_after", "ray.height", "ray.slope"],
            ["height", "slope"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_rayleigh_range_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated RayleighRangePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("rayleigh_range", "RayleighRangePropagate", ["waist_radius", "wavelength", "index"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_beam_radius_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated BeamRadiusPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("beam_radius", "BeamRadiusPropagate", ["waist_radius", "rayleigh_range", "z"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_wavefront_curvature_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated WavefrontCurvaturePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("wavefront_curvature", "WavefrontCurvaturePropagate", ["rayleigh_range", "z"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated GouyPhasePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("gouy_phase", "GouyPhasePropagate", ["rayleigh_range", "z"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_divergence_half_angle_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated DivergenceHalfAnglePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("divergence_half_angle", "DivergenceHalfAnglePropagate", ["waist_radius", "wavelength", "index"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_waist_from_beam_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated WaistFromBeamPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("waist_from_beam", "WaistFromBeamPropagate", ["beam_radius", "curvature", "wavelength", "index"],
            ["radius", "position"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_rayleigh_range_m2_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated RayleighRangeM2Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("rayleigh_range_m2", "RayleighRangeM2Propagate", ["waist_radius", "wavelength", "index", "m2"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_divergence_half_angle_m2_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated DivergenceHalfAngleM2Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("divergence_half_angle_m2", "DivergenceHalfAngleM2Propagate", ["waist_radius", "wavelength", "index", "m2"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_hermite_gauss_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <param name="m">An exact integer input.</param>
    /// <param name="n">An exact integer input.</param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated GouyPhaseHermiteGaussPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, uint m, uint n)
    {
        return Propagator.Run("gouy_phase_hermite_gauss", "GouyPhaseHermiteGaussPropagate", ["rayleigh_range", "z"],
            ["value"], false, values, stdDevs, correlation, (int)m, (int)n);
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_laguerre_gauss_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <param name="p">An exact integer input.</param>
    /// <param name="l">An exact integer input.</param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated GouyPhaseLaguerreGaussPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, uint p, int l)
    {
        return Propagator.Run("gouy_phase_laguerre_gauss", "GouyPhaseLaguerreGaussPropagate", ["rayleigh_range", "z"],
            ["value"], false, values, stdDevs, correlation, (int)p, (int)l);
    }

    /// <summary>Calls <c>rm_paraxial_waist_after_system_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated WaistAfterSystemPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("waist_after_system", "WaistAfterSystemPropagate", ["m.a", "m.b", "m.c", "m.d", "waist.radius", "waist.position", "wavelength", "index_in", "index_out"],
            ["radius", "position"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_mode_matching_distances_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated ModeMatchingDistancesPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("mode_matching_distances", "ModeMatchingDistancesPropagate", ["waist_in", "waist_out", "focal_length", "wavelength", "index"],
            ["distance_in", "distance_out"], true, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_system_image_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated SystemImagePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("system_image", "SystemImagePropagate", ["m.a", "m.b", "m.c", "m.d", "object_distance"],
            ["distance", "magnification"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_cardinal_points_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated CardinalPointsPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("cardinal_points", "CardinalPointsPropagate", ["m.a", "m.b", "m.c", "m.d", "index_in", "index_out"],
            ["power", "front_focal_point", "back_focal_point", "front_principal_point", "back_principal_point", "front_nodal_point", "back_nodal_point"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_matrix_from_cardinal_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated MatrixFromCardinalPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("matrix_from_cardinal", "MatrixFromCardinalPropagate", ["power", "front_principal_point", "back_principal_point", "index_in", "index_out"],
            ["a", "b", "c", "d"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_g_parameter_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated GParameterPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("g_parameter", "GParameterPropagate", ["length", "curvature"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_one_pass_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated GouyPhaseOnePassPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("gouy_phase_one_pass", "GouyPhaseOnePassPropagate", ["length", "curvature_1", "curvature_2"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_cavity_waist_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated CavityWaistPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("cavity_waist", "CavityWaistPropagate", ["length", "curvature_1", "curvature_2", "wavelength"],
            ["radius", "position"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_mirror_spot_radii_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated MirrorSpotRadiiPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("mirror_spot_radii", "MirrorSpotRadiiPropagate", ["length", "curvature_1", "curvature_2", "wavelength"],
            ["mirror_1", "mirror_2"], true, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_thick_lens_matrix_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated ThickLensMatrixPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("thick_lens_matrix", "ThickLensMatrixPropagate", ["curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"],
            ["a", "b", "c", "d"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_thick_lens_focal_length_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated ThickLensFocalLengthPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("thick_lens_focal_length", "ThickLensFocalLengthPropagate", ["curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_thin_lens_image_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated ThinLensImagePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("thin_lens_image", "ThinLensImagePropagate", ["focal_length", "object_distance"],
            ["distance", "magnification"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_abbe_number_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated AbbeNumberPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("abbe_number", "AbbeNumberPropagate", ["index_d", "index_f", "index_c"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_partial_dispersion_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated PartialDispersionPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("partial_dispersion", "PartialDispersionPropagate", ["index_short", "index_long", "index_f", "index_c"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_axial_colour_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated AxialColourPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("axial_colour", "AxialColourPropagate", ["focal_length", "abbe"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_achromat_powers_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated AchromatPowersPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("achromat_powers", "AchromatPowersPropagate", ["power", "abbe_1", "abbe_2"],
            ["power_1", "power_2"], true, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_secondary_spectrum_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated SecondarySpectrumPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("secondary_spectrum", "SecondarySpectrumPropagate", ["focal_length", "partial_1", "abbe_1", "partial_2", "abbe_2"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_surface_seidel_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated SurfaceSeidelPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("surface_seidel", "SurfaceSeidelPropagate", ["curvature", "index_before", "index_after", "marginal.height", "marginal.slope", "chief.height", "chief.slope"],
            ["spherical", "coma", "astigmatism", "petzval", "distortion"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_stop_shift_seidel_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated StopShiftSeidelPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("stop_shift_seidel", "StopShiftSeidelPropagate", ["sums.spherical", "sums.coma", "sums.astigmatism", "sums.petzval", "sums.distortion", "e"],
            ["spherical", "coma", "astigmatism", "petzval", "distortion"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_thin_lens_seidel_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated ThinLensSeidelPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("thin_lens_seidel", "ThinLensSeidelPropagate", ["power", "lens_index", "shape", "position", "height", "lagrange"],
            ["spherical", "coma", "astigmatism", "petzval", "distortion"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_best_form_shape_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated BestFormShapePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("best_form_shape", "BestFormShapePropagate", ["lens_index", "position"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_compose_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated ComposePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("compose", "ComposePropagate", ["second.a", "second.b", "second.c", "second.d", "first.a", "first.b", "first.c", "first.d"],
            ["a", "b", "c", "d"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_trace_ray_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated TraceRayPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("trace_ray", "TraceRayPropagate", ["m.a", "m.b", "m.c", "m.d", "ray.height", "ray.slope"],
            ["height", "slope"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_determinant_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated DeterminantPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("determinant", "DeterminantPropagate", ["m.a", "m.b", "m.c", "m.d"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_matrix_power_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <param name="n">An exact integer input.</param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated MatrixPowerPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, uint n)
    {
        return Propagator.Run("matrix_power", "MatrixPowerPropagate", ["m.a", "m.b", "m.c", "m.d"],
            ["a", "b", "c", "d"], false, values, stdDevs, correlation, (int)n);
    }

    /// <summary>Calls <c>rm_paraxial_transform_q_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated TransformQPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("transform_q", "TransformQPropagate", ["m.a", "m.b", "m.c", "m.d", "q.re", "q.im"],
            ["re", "im"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_mode_overlap_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated ModeOverlapPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("mode_overlap", "ModeOverlapPropagate", ["q1.re", "q1.im", "q2.re", "q2.im"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_round_trip_q_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated RoundTripQPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("round_trip_q", "RoundTripQPropagate", ["m.a", "m.b", "m.c", "m.d"],
            ["re", "im"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_round_trip_gouy_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated RoundTripGouyPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("round_trip_gouy", "RoundTripGouyPropagate", ["m.a", "m.b", "m.c", "m.d"],
            ["value"], false, values, stdDevs, correlation);
    }

    /// <summary>Calls <c>rm_paraxial_round_trip_stability_propagate</c>.</summary>
    /// <param name="values">The inputs in the order of the plain call.</param>
    /// <param name="stdDevs">One standard deviation for each input.</param>
    /// <param name="correlation">The correlation matrix, or null for the identity.
    /// </param>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    public static Propagated RoundTripStabilityPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        return Propagator.Run("round_trip_stability", "RoundTripStabilityPropagate", ["m.a", "m.b", "m.c", "m.d"],
            ["value"], false, values, stdDevs, correlation);
    }
}
