using RiceMath.Paraxial;

namespace RiceMath.Paraxial.Tests;

/// <summary>Calls each Propagate method by its C name.
/// Made by tools/csharp/gen_uncertain.py.</summary>
internal static class UncertainCalls
{
    internal static Propagated Call(string function, double[] values, double[] stdDevs,
        double[,]? correlation, int extra) =>
        function switch
        {
            "propagation" => ParaxialUncertain.PropagationPropagate(values, stdDevs, correlation),
            "thin_lens" => ParaxialUncertain.ThinLensPropagate(values, stdDevs, correlation),
            "curved_mirror" => ParaxialUncertain.CurvedMirrorPropagate(values, stdDevs, correlation),
            "curved_interface" => ParaxialUncertain.CurvedInterfacePropagate(values, stdDevs, correlation),
            "grin_medium" => ParaxialUncertain.GrinMediumPropagate(values, stdDevs, correlation),
            "real_transfer" => ParaxialUncertain.RealTransferPropagate(values, stdDevs, correlation),
            "real_refract" => ParaxialUncertain.RealRefractPropagate(values, stdDevs, correlation),
            "rayleigh_range" => ParaxialUncertain.RayleighRangePropagate(values, stdDevs, correlation),
            "beam_radius" => ParaxialUncertain.BeamRadiusPropagate(values, stdDevs, correlation),
            "wavefront_curvature" => ParaxialUncertain.WavefrontCurvaturePropagate(values, stdDevs, correlation),
            "gouy_phase" => ParaxialUncertain.GouyPhasePropagate(values, stdDevs, correlation),
            "divergence_half_angle" => ParaxialUncertain.DivergenceHalfAnglePropagate(values, stdDevs, correlation),
            "waist_from_beam" => ParaxialUncertain.WaistFromBeamPropagate(values, stdDevs, correlation),
            "rayleigh_range_m2" => ParaxialUncertain.RayleighRangeM2Propagate(values, stdDevs, correlation),
            "divergence_half_angle_m2" => ParaxialUncertain.DivergenceHalfAngleM2Propagate(values, stdDevs, correlation),
            "gouy_phase_hermite_gauss" => ParaxialUncertain.GouyPhaseHermiteGaussPropagate(values, stdDevs, correlation, (uint)extra, (uint)extra),
            "gouy_phase_laguerre_gauss" => ParaxialUncertain.GouyPhaseLaguerreGaussPropagate(values, stdDevs, correlation, (uint)extra, extra),
            "waist_after_system" => ParaxialUncertain.WaistAfterSystemPropagate(values, stdDevs, correlation),
            "mode_matching_distances" => ParaxialUncertain.ModeMatchingDistancesPropagate(values, stdDevs, correlation),
            "system_image" => ParaxialUncertain.SystemImagePropagate(values, stdDevs, correlation),
            "cardinal_points" => ParaxialUncertain.CardinalPointsPropagate(values, stdDevs, correlation),
            "matrix_from_cardinal" => ParaxialUncertain.MatrixFromCardinalPropagate(values, stdDevs, correlation),
            "g_parameter" => ParaxialUncertain.GParameterPropagate(values, stdDevs, correlation),
            "gouy_phase_one_pass" => ParaxialUncertain.GouyPhaseOnePassPropagate(values, stdDevs, correlation),
            "cavity_waist" => ParaxialUncertain.CavityWaistPropagate(values, stdDevs, correlation),
            "mirror_spot_radii" => ParaxialUncertain.MirrorSpotRadiiPropagate(values, stdDevs, correlation),
            "thick_lens_matrix" => ParaxialUncertain.ThickLensMatrixPropagate(values, stdDevs, correlation),
            "thick_lens_focal_length" => ParaxialUncertain.ThickLensFocalLengthPropagate(values, stdDevs, correlation),
            "thin_lens_image" => ParaxialUncertain.ThinLensImagePropagate(values, stdDevs, correlation),
            "abbe_number" => ParaxialUncertain.AbbeNumberPropagate(values, stdDevs, correlation),
            "partial_dispersion" => ParaxialUncertain.PartialDispersionPropagate(values, stdDevs, correlation),
            "axial_colour" => ParaxialUncertain.AxialColourPropagate(values, stdDevs, correlation),
            "achromat_powers" => ParaxialUncertain.AchromatPowersPropagate(values, stdDevs, correlation),
            "secondary_spectrum" => ParaxialUncertain.SecondarySpectrumPropagate(values, stdDevs, correlation),
            "surface_seidel" => ParaxialUncertain.SurfaceSeidelPropagate(values, stdDevs, correlation),
            "stop_shift_seidel" => ParaxialUncertain.StopShiftSeidelPropagate(values, stdDevs, correlation),
            "thin_lens_seidel" => ParaxialUncertain.ThinLensSeidelPropagate(values, stdDevs, correlation),
            "best_form_shape" => ParaxialUncertain.BestFormShapePropagate(values, stdDevs, correlation),
            "compose" => ParaxialUncertain.ComposePropagate(values, stdDevs, correlation),
            "trace_ray" => ParaxialUncertain.TraceRayPropagate(values, stdDevs, correlation),
            "determinant" => ParaxialUncertain.DeterminantPropagate(values, stdDevs, correlation),
            "matrix_power" => ParaxialUncertain.MatrixPowerPropagate(values, stdDevs, correlation, (uint)extra),
            "transform_q" => ParaxialUncertain.TransformQPropagate(values, stdDevs, correlation),
            "mode_overlap" => ParaxialUncertain.ModeOverlapPropagate(values, stdDevs, correlation),
            "round_trip_q" => ParaxialUncertain.RoundTripQPropagate(values, stdDevs, correlation),
            "round_trip_gouy" => ParaxialUncertain.RoundTripGouyPropagate(values, stdDevs, correlation),
            "round_trip_stability" => ParaxialUncertain.RoundTripStabilityPropagate(values, stdDevs, correlation),
            _ => throw new ArgumentException("unknown function " + function),
        };
}
