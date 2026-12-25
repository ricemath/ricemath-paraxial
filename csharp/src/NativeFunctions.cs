using System.Runtime.InteropServices;
using System.Runtime.CompilerServices;

namespace RiceMath.Paraxial;

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_paraxial_propagation")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Propagation(double distance, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_propagation_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PropagationF32(float distance, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thin_lens")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThinLens(double focalLength, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thin_lens_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThinLensF32(float focalLength, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_curved_mirror")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CurvedMirror(double curvature, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_curved_mirror_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CurvedMirrorF32(float curvature, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_curved_interface")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CurvedInterface(double curvature, double indexBefore, double indexAfter, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_curved_interface_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CurvedInterfaceF32(float curvature, float indexBefore, float indexAfter, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_compose")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Compose(in RayMatrix second, in RayMatrix first, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_compose_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ComposeF32(in RayMatrixF32 second, in RayMatrixF32 first, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_trace_ray")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int TraceRay(in RayMatrix m, in Ray ray, out Ray result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_trace_ray_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int TraceRayF32(in RayMatrixF32 m, in RayF32 ray, out RayF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_determinant")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Determinant(in RayMatrix m, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_determinant_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int DeterminantF32(in RayMatrixF32 m, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_rayleigh_range")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RayleighRange(double waistRadius, double wavelength, double index, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_rayleigh_range_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RayleighRangeF32(float waistRadius, float wavelength, float index, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_beam_radius")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int BeamRadius(double waistRadius, double rayleighRange, double z, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_beam_radius_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int BeamRadiusF32(float waistRadius, float rayleighRange, float z, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_wavefront_curvature")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int WavefrontCurvature(double rayleighRange, double z, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_wavefront_curvature_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int WavefrontCurvatureF32(float rayleighRange, float z, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_gouy_phase")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GouyPhase(double rayleighRange, double z, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_gouy_phase_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GouyPhaseF32(float rayleighRange, float z, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_divergence_half_angle")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int DivergenceHalfAngle(double waistRadius, double wavelength, double index, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_divergence_half_angle_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int DivergenceHalfAngleF32(float waistRadius, float wavelength, float index, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_waist_from_beam")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int WaistFromBeam(double beamRadius, double curvature, double wavelength, double index, out Waist result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_waist_from_beam_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int WaistFromBeamF32(float beamRadius, float curvature, float wavelength, float index, out WaistF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_transform_q")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int TransformQ(in RayMatrix m, in Complex q, out Complex result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_transform_q_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int TransformQF32(in RayMatrixF32 m, in ComplexF32 q, out ComplexF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_waist_after_system")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int WaistAfterSystem(in RayMatrix m, in Waist waist, double wavelength, double indexIn, double indexOut, out Waist result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_waist_after_system_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int WaistAfterSystemF32(in RayMatrixF32 m, in WaistF32 waist, float wavelength, float indexIn, float indexOut, out WaistF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_g_parameter")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GParameter(double length, double curvature, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_g_parameter_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GParameterF32(float length, float curvature, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_cavity_waist")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CavityWaist(double length, double curvature1, double curvature2, double wavelength, out Waist result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_cavity_waist_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CavityWaistF32(float length, float curvature1, float curvature2, float wavelength, out WaistF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_gouy_phase_one_pass")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GouyPhaseOnePass(double length, double curvature1, double curvature2, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_gouy_phase_one_pass_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GouyPhaseOnePassF32(float length, float curvature1, float curvature2, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thick_lens_matrix")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThickLensMatrix(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thick_lens_matrix_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThickLensMatrixF32(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thick_lens_focal_length")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThickLensFocalLength(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thick_lens_focal_length_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThickLensFocalLengthF32(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thin_lens_image")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThinLensImage(double focalLength, double objectDistance, out Image result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thin_lens_image_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThinLensImageF32(float focalLength, float objectDistance, out ImageF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_cardinal_points")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CardinalPoints(in RayMatrix m, double indexIn, double indexOut, out CardinalPointsResult result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_cardinal_points_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CardinalPointsF32(in RayMatrixF32 m, float indexIn, float indexOut, out CardinalPointsResultF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_surface_seidel")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SurfaceSeidel(double curvature, double indexBefore, double indexAfter, in Ray marginal, in Ray chief, out SeidelSums result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_surface_seidel_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SurfaceSeidelF32(float curvature, float indexBefore, float indexAfter, in RayF32 marginal, in RayF32 chief, out SeidelSumsF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_grin_medium")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GrinMedium(double length, double gradient, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_grin_medium_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GrinMediumF32(float length, float gradient, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_real_refract")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RealRefract(double curvature, double indexBefore, double indexAfter, in Ray ray, out Ray result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_real_refract_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RealRefractF32(float curvature, float indexBefore, float indexAfter, in RayF32 ray, out RayF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_real_transfer")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RealTransfer(double distance, in Ray ray, out Ray result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_real_transfer_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RealTransferF32(float distance, in RayF32 ray, out RayF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_abbe_number")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AbbeNumber(double indexD, double indexF, double indexC, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_abbe_number_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AbbeNumberF32(float indexD, float indexF, float indexC, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_partial_dispersion")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PartialDispersion(double indexShort, double indexLong, double indexF, double indexC, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_partial_dispersion_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PartialDispersionF32(float indexShort, float indexLong, float indexF, float indexC, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_axial_colour")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AxialColour(double focalLength, double abbe, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_axial_colour_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AxialColourF32(float focalLength, float abbe, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_secondary_spectrum")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SecondarySpectrum(double focalLength, double partial1, double abbe1, double partial2, double abbe2, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_secondary_spectrum_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SecondarySpectrumF32(float focalLength, float partial1, float abbe1, float partial2, float abbe2, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_stop_shift_seidel")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int StopShiftSeidel(in SeidelSums sums, double e, out SeidelSums result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_stop_shift_seidel_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int StopShiftSeidelF32(in SeidelSumsF32 sums, float e, out SeidelSumsF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thin_lens_seidel")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThinLensSeidel(double power, double lensIndex, double shape, double position, double height, double lagrange, out SeidelSums result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_thin_lens_seidel_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ThinLensSeidelF32(float power, float lensIndex, float shape, float position, float height, float lagrange, out SeidelSumsF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_best_form_shape")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int BestFormShape(double lensIndex, double position, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_best_form_shape_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int BestFormShapeF32(float lensIndex, float position, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_mode_overlap")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ModeOverlap(in Complex q1, in Complex q2, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_mode_overlap_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ModeOverlapF32(in ComplexF32 q1, in ComplexF32 q2, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_system_image")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SystemImage(in RayMatrix m, double objectDistance, out Image result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_system_image_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SystemImageF32(in RayMatrixF32 m, float objectDistance, out ImageF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_matrix_from_cardinal")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MatrixFromCardinal(double power, double frontPrincipalPoint, double backPrincipalPoint, double indexIn, double indexOut, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_matrix_from_cardinal_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MatrixFromCardinalF32(float power, float frontPrincipalPoint, float backPrincipalPoint, float indexIn, float indexOut, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_round_trip_stability")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RoundTripStability(in RayMatrix m, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_round_trip_stability_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RoundTripStabilityF32(in RayMatrixF32 m, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_round_trip_q")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RoundTripQ(in RayMatrix m, out Complex result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_round_trip_q_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RoundTripQF32(in RayMatrixF32 m, out ComplexF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_round_trip_gouy")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RoundTripGouy(in RayMatrix m, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_round_trip_gouy_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RoundTripGouyF32(in RayMatrixF32 m, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_rayleigh_range_m2")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RayleighRangeM2(double waistRadius, double wavelength, double index, double m2, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_rayleigh_range_m2_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int RayleighRangeM2F32(float waistRadius, float wavelength, float index, float m2, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_divergence_half_angle_m2")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int DivergenceHalfAngleM2(double waistRadius, double wavelength, double index, double m2, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_divergence_half_angle_m2_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int DivergenceHalfAngleM2F32(float waistRadius, float wavelength, float index, float m2, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_gouy_phase_hermite_gauss")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GouyPhaseHermiteGauss(double rayleighRange, double z, uint m, uint n, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_gouy_phase_hermite_gauss_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GouyPhaseHermiteGaussF32(float rayleighRange, float z, uint m, uint n, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_gouy_phase_laguerre_gauss")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GouyPhaseLaguerreGauss(double rayleighRange, double z, uint p, int l, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_gouy_phase_laguerre_gauss_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GouyPhaseLaguerreGaussF32(float rayleighRange, float z, uint p, int l, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_matrix_power")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MatrixPower(in RayMatrix m, uint n, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_matrix_power_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MatrixPowerF32(in RayMatrixF32 m, uint n, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_mirror_spot_radii")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MirrorSpotRadii(double length, double curvature1, double curvature2, double wavelength, out double outMirror1, out double outMirror2, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_mirror_spot_radii_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MirrorSpotRadiiF32(float length, float curvature1, float curvature2, float wavelength, out float outMirror1, out float outMirror2, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_mode_matching_distances")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ModeMatchingDistances(double waistIn, double waistOut, double focalLength, double wavelength, double index, out double outDistanceIn, out double outDistanceOut, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_mode_matching_distances_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ModeMatchingDistancesF32(float waistIn, float waistOut, float focalLength, float wavelength, float index, out float outDistanceIn, out float outDistanceOut, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_achromat_powers")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AchromatPowers(double power, double abbe1, double abbe2, out double outPower1, out double outPower2, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_achromat_powers_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AchromatPowersF32(float power, float abbe1, float abbe2, out float outPower1, out float outPower2, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_system_seidel")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SystemSeidel(ReadOnlySpan<double> curvatures, nuint curvaturesLen, ReadOnlySpan<double> indices, nuint indicesLen, ReadOnlySpan<double> gaps, nuint gapsLen, in Ray marginal, in Ray chief, out SeidelSums result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_system_seidel_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SystemSeidelF32(ReadOnlySpan<float> curvatures, nuint curvaturesLen, ReadOnlySpan<float> indices, nuint indicesLen, ReadOnlySpan<float> gaps, nuint gapsLen, in RayF32 marginal, in RayF32 chief, out SeidelSumsF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_system_matrix")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SystemMatrix(ReadOnlySpan<RayMatrix> elements, nuint elementsLen, out RayMatrix result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_system_matrix_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SystemMatrixF32(ReadOnlySpan<RayMatrixF32> elements, nuint elementsLen, out RayMatrixF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_hermite_gauss_amplitude")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int HermiteGaussAmplitude(uint l, uint m, double x, double y, double z, double waistRadius, double wavelength, double index, out Complex result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_hermite_gauss_amplitude_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int HermiteGaussAmplitudeF32(uint l, uint m, float x, float y, float z, float waistRadius, float wavelength, float index, out ComplexF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_hermite_gauss_intensity")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int HermiteGaussIntensity(uint l, uint m, double x, double y, double z, double waistRadius, double wavelength, double index, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_hermite_gauss_intensity_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int HermiteGaussIntensityF32(uint l, uint m, float x, float y, float z, float waistRadius, float wavelength, float index, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_laguerre_gauss_amplitude")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LaguerreGaussAmplitude(uint p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index, out Complex result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_laguerre_gauss_amplitude_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LaguerreGaussAmplitudeF32(uint p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index, out ComplexF32 result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_laguerre_gauss_intensity")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LaguerreGaussIntensity(uint p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index, out double result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_laguerre_gauss_intensity_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LaguerreGaussIntensityF32(uint p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index, out float result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_elliptical_gauss_amplitude")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int EllipticalGaussAmplitude(double x, double y, double z, double waistX, double waistY, double z0X, double z0Y, double wavelength, double index, out Complex result, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_elliptical_gauss_amplitude_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int EllipticalGaussAmplitudeF32(float x, float y, float z, float waistX, float waistY, float z0X, float z0Y, float wavelength, float index, out ComplexF32 result, out ErrorDetail detail);
}
