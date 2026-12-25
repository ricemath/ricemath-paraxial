namespace RiceMath.Paraxial;

public static partial class Paraxial
{
    /// <summary>Calls <c>rm_paraxial_propagation</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix Propagation(double distance)
    {
        int code = Native.Propagation(distance, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("Propagation", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_propagation_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 Propagation(float distance)
    {
        int code = Native.PropagationF32(distance, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("Propagation", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thin_lens</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix ThinLens(double focalLength)
    {
        int code = Native.ThinLens(focalLength, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThinLens", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thin_lens_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 ThinLens(float focalLength)
    {
        int code = Native.ThinLensF32(focalLength, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThinLens", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_curved_mirror</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix CurvedMirror(double curvature)
    {
        int code = Native.CurvedMirror(curvature, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("CurvedMirror", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_curved_mirror_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 CurvedMirror(float curvature)
    {
        int code = Native.CurvedMirrorF32(curvature, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("CurvedMirror", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_curved_interface</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix CurvedInterface(double curvature, double indexBefore, double indexAfter)
    {
        int code = Native.CurvedInterface(curvature, indexBefore, indexAfter, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("CurvedInterface", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_curved_interface_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 CurvedInterface(float curvature, float indexBefore, float indexAfter)
    {
        int code = Native.CurvedInterfaceF32(curvature, indexBefore, indexAfter, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("CurvedInterface", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_compose</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix Compose(RayMatrix second, RayMatrix first)
    {
        int code = Native.Compose(in second, in first, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("Compose", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_compose_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 Compose(RayMatrixF32 second, RayMatrixF32 first)
    {
        int code = Native.ComposeF32(in second, in first, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("Compose", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_trace_ray</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Ray TraceRay(RayMatrix m, Ray ray)
    {
        int code = Native.TraceRay(in m, in ray, out Ray result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("TraceRay", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_trace_ray_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayF32 TraceRay(RayMatrixF32 m, RayF32 ray)
    {
        int code = Native.TraceRayF32(in m, in ray, out RayF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("TraceRay", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_determinant</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double Determinant(RayMatrix m)
    {
        int code = Native.Determinant(in m, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("Determinant", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_determinant_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float Determinant(RayMatrixF32 m)
    {
        int code = Native.DeterminantF32(in m, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("Determinant", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_rayleigh_range</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double RayleighRange(double waistRadius, double wavelength, double index)
    {
        int code = Native.RayleighRange(waistRadius, wavelength, index, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RayleighRange", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_rayleigh_range_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float RayleighRange(float waistRadius, float wavelength, float index)
    {
        int code = Native.RayleighRangeF32(waistRadius, wavelength, index, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RayleighRange", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_beam_radius</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double BeamRadius(double waistRadius, double rayleighRange, double z)
    {
        int code = Native.BeamRadius(waistRadius, rayleighRange, z, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("BeamRadius", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_beam_radius_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float BeamRadius(float waistRadius, float rayleighRange, float z)
    {
        int code = Native.BeamRadiusF32(waistRadius, rayleighRange, z, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("BeamRadius", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_wavefront_curvature</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double WavefrontCurvature(double rayleighRange, double z)
    {
        int code = Native.WavefrontCurvature(rayleighRange, z, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("WavefrontCurvature", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_wavefront_curvature_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float WavefrontCurvature(float rayleighRange, float z)
    {
        int code = Native.WavefrontCurvatureF32(rayleighRange, z, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("WavefrontCurvature", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double GouyPhase(double rayleighRange, double z)
    {
        int code = Native.GouyPhase(rayleighRange, z, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GouyPhase", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float GouyPhase(float rayleighRange, float z)
    {
        int code = Native.GouyPhaseF32(rayleighRange, z, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GouyPhase", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_divergence_half_angle</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double DivergenceHalfAngle(double waistRadius, double wavelength, double index)
    {
        int code = Native.DivergenceHalfAngle(waistRadius, wavelength, index, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("DivergenceHalfAngle", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_divergence_half_angle_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float DivergenceHalfAngle(float waistRadius, float wavelength, float index)
    {
        int code = Native.DivergenceHalfAngleF32(waistRadius, wavelength, index, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("DivergenceHalfAngle", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_waist_from_beam</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Waist WaistFromBeam(double beamRadius, double curvature, double wavelength, double index)
    {
        int code = Native.WaistFromBeam(beamRadius, curvature, wavelength, index, out Waist result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("WaistFromBeam", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_waist_from_beam_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static WaistF32 WaistFromBeam(float beamRadius, float curvature, float wavelength, float index)
    {
        int code = Native.WaistFromBeamF32(beamRadius, curvature, wavelength, index, out WaistF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("WaistFromBeam", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_transform_q</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Complex TransformQ(RayMatrix m, Complex q)
    {
        int code = Native.TransformQ(in m, in q, out Complex result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("TransformQ", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_transform_q_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static ComplexF32 TransformQ(RayMatrixF32 m, ComplexF32 q)
    {
        int code = Native.TransformQF32(in m, in q, out ComplexF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("TransformQ", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_waist_after_system</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Waist WaistAfterSystem(RayMatrix m, Waist waist, double wavelength, double indexIn, double indexOut)
    {
        int code = Native.WaistAfterSystem(in m, in waist, wavelength, indexIn, indexOut, out Waist result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("WaistAfterSystem", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_waist_after_system_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static WaistF32 WaistAfterSystem(RayMatrixF32 m, WaistF32 waist, float wavelength, float indexIn, float indexOut)
    {
        int code = Native.WaistAfterSystemF32(in m, in waist, wavelength, indexIn, indexOut, out WaistF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("WaistAfterSystem", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_g_parameter</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double GParameter(double length, double curvature)
    {
        int code = Native.GParameter(length, curvature, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GParameter", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_g_parameter_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float GParameter(float length, float curvature)
    {
        int code = Native.GParameterF32(length, curvature, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GParameter", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_cavity_waist</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Waist CavityWaist(double length, double curvature1, double curvature2, double wavelength)
    {
        int code = Native.CavityWaist(length, curvature1, curvature2, wavelength, out Waist result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("CavityWaist", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_cavity_waist_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static WaistF32 CavityWaist(float length, float curvature1, float curvature2, float wavelength)
    {
        int code = Native.CavityWaistF32(length, curvature1, curvature2, wavelength, out WaistF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("CavityWaist", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_one_pass</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double GouyPhaseOnePass(double length, double curvature1, double curvature2)
    {
        int code = Native.GouyPhaseOnePass(length, curvature1, curvature2, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GouyPhaseOnePass", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_one_pass_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float GouyPhaseOnePass(float length, float curvature1, float curvature2)
    {
        int code = Native.GouyPhaseOnePassF32(length, curvature1, curvature2, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GouyPhaseOnePass", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thick_lens_matrix</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix ThickLensMatrix(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex)
    {
        int code = Native.ThickLensMatrix(curvature1, curvature2, thickness, lensIndex, mediumIndex, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThickLensMatrix", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thick_lens_matrix_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 ThickLensMatrix(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex)
    {
        int code = Native.ThickLensMatrixF32(curvature1, curvature2, thickness, lensIndex, mediumIndex, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThickLensMatrix", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thick_lens_focal_length</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double ThickLensFocalLength(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex)
    {
        int code = Native.ThickLensFocalLength(curvature1, curvature2, thickness, lensIndex, mediumIndex, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThickLensFocalLength", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thick_lens_focal_length_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float ThickLensFocalLength(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex)
    {
        int code = Native.ThickLensFocalLengthF32(curvature1, curvature2, thickness, lensIndex, mediumIndex, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThickLensFocalLength", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thin_lens_image</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Image ThinLensImage(double focalLength, double objectDistance)
    {
        int code = Native.ThinLensImage(focalLength, objectDistance, out Image result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThinLensImage", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thin_lens_image_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static ImageF32 ThinLensImage(float focalLength, float objectDistance)
    {
        int code = Native.ThinLensImageF32(focalLength, objectDistance, out ImageF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThinLensImage", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_cardinal_points</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static CardinalPointsResult CardinalPoints(RayMatrix m, double indexIn, double indexOut)
    {
        int code = Native.CardinalPoints(in m, indexIn, indexOut, out CardinalPointsResult result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("CardinalPoints", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_cardinal_points_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static CardinalPointsResultF32 CardinalPoints(RayMatrixF32 m, float indexIn, float indexOut)
    {
        int code = Native.CardinalPointsF32(in m, indexIn, indexOut, out CardinalPointsResultF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("CardinalPoints", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_surface_seidel</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static SeidelSums SurfaceSeidel(double curvature, double indexBefore, double indexAfter, Ray marginal, Ray chief)
    {
        int code = Native.SurfaceSeidel(curvature, indexBefore, indexAfter, in marginal, in chief, out SeidelSums result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SurfaceSeidel", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_surface_seidel_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static SeidelSumsF32 SurfaceSeidel(float curvature, float indexBefore, float indexAfter, RayF32 marginal, RayF32 chief)
    {
        int code = Native.SurfaceSeidelF32(curvature, indexBefore, indexAfter, in marginal, in chief, out SeidelSumsF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SurfaceSeidel", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_grin_medium</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix GrinMedium(double length, double gradient)
    {
        int code = Native.GrinMedium(length, gradient, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GrinMedium", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_grin_medium_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 GrinMedium(float length, float gradient)
    {
        int code = Native.GrinMediumF32(length, gradient, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GrinMedium", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_real_refract</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Ray RealRefract(double curvature, double indexBefore, double indexAfter, Ray ray)
    {
        int code = Native.RealRefract(curvature, indexBefore, indexAfter, in ray, out Ray result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RealRefract", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_real_refract_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayF32 RealRefract(float curvature, float indexBefore, float indexAfter, RayF32 ray)
    {
        int code = Native.RealRefractF32(curvature, indexBefore, indexAfter, in ray, out RayF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RealRefract", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_real_transfer</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Ray RealTransfer(double distance, Ray ray)
    {
        int code = Native.RealTransfer(distance, in ray, out Ray result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RealTransfer", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_real_transfer_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayF32 RealTransfer(float distance, RayF32 ray)
    {
        int code = Native.RealTransferF32(distance, in ray, out RayF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RealTransfer", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_abbe_number</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double AbbeNumber(double indexD, double indexF, double indexC)
    {
        int code = Native.AbbeNumber(indexD, indexF, indexC, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("AbbeNumber", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_abbe_number_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float AbbeNumber(float indexD, float indexF, float indexC)
    {
        int code = Native.AbbeNumberF32(indexD, indexF, indexC, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("AbbeNumber", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_partial_dispersion</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double PartialDispersion(double indexShort, double indexLong, double indexF, double indexC)
    {
        int code = Native.PartialDispersion(indexShort, indexLong, indexF, indexC, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("PartialDispersion", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_partial_dispersion_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float PartialDispersion(float indexShort, float indexLong, float indexF, float indexC)
    {
        int code = Native.PartialDispersionF32(indexShort, indexLong, indexF, indexC, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("PartialDispersion", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_axial_colour</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double AxialColour(double focalLength, double abbe)
    {
        int code = Native.AxialColour(focalLength, abbe, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("AxialColour", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_axial_colour_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float AxialColour(float focalLength, float abbe)
    {
        int code = Native.AxialColourF32(focalLength, abbe, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("AxialColour", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_secondary_spectrum</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double SecondarySpectrum(double focalLength, double partial1, double abbe1, double partial2, double abbe2)
    {
        int code = Native.SecondarySpectrum(focalLength, partial1, abbe1, partial2, abbe2, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SecondarySpectrum", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_secondary_spectrum_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float SecondarySpectrum(float focalLength, float partial1, float abbe1, float partial2, float abbe2)
    {
        int code = Native.SecondarySpectrumF32(focalLength, partial1, abbe1, partial2, abbe2, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SecondarySpectrum", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_stop_shift_seidel</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static SeidelSums StopShiftSeidel(SeidelSums sums, double e)
    {
        int code = Native.StopShiftSeidel(in sums, e, out SeidelSums result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("StopShiftSeidel", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_stop_shift_seidel_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static SeidelSumsF32 StopShiftSeidel(SeidelSumsF32 sums, float e)
    {
        int code = Native.StopShiftSeidelF32(in sums, e, out SeidelSumsF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("StopShiftSeidel", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thin_lens_seidel</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static SeidelSums ThinLensSeidel(double power, double lensIndex, double shape, double position, double height, double lagrange)
    {
        int code = Native.ThinLensSeidel(power, lensIndex, shape, position, height, lagrange, out SeidelSums result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThinLensSeidel", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_thin_lens_seidel_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static SeidelSumsF32 ThinLensSeidel(float power, float lensIndex, float shape, float position, float height, float lagrange)
    {
        int code = Native.ThinLensSeidelF32(power, lensIndex, shape, position, height, lagrange, out SeidelSumsF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ThinLensSeidel", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_best_form_shape</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double BestFormShape(double lensIndex, double position)
    {
        int code = Native.BestFormShape(lensIndex, position, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("BestFormShape", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_best_form_shape_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float BestFormShape(float lensIndex, float position)
    {
        int code = Native.BestFormShapeF32(lensIndex, position, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("BestFormShape", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_mode_overlap</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double ModeOverlap(Complex q1, Complex q2)
    {
        int code = Native.ModeOverlap(in q1, in q2, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ModeOverlap", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_mode_overlap_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float ModeOverlap(ComplexF32 q1, ComplexF32 q2)
    {
        int code = Native.ModeOverlapF32(in q1, in q2, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ModeOverlap", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_system_image</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Image SystemImage(RayMatrix m, double objectDistance)
    {
        int code = Native.SystemImage(in m, objectDistance, out Image result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SystemImage", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_system_image_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static ImageF32 SystemImage(RayMatrixF32 m, float objectDistance)
    {
        int code = Native.SystemImageF32(in m, objectDistance, out ImageF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SystemImage", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_matrix_from_cardinal</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix MatrixFromCardinal(double power, double frontPrincipalPoint, double backPrincipalPoint, double indexIn, double indexOut)
    {
        int code = Native.MatrixFromCardinal(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("MatrixFromCardinal", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_matrix_from_cardinal_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 MatrixFromCardinal(float power, float frontPrincipalPoint, float backPrincipalPoint, float indexIn, float indexOut)
    {
        int code = Native.MatrixFromCardinalF32(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("MatrixFromCardinal", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_round_trip_stability</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double RoundTripStability(RayMatrix m)
    {
        int code = Native.RoundTripStability(in m, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RoundTripStability", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_round_trip_stability_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float RoundTripStability(RayMatrixF32 m)
    {
        int code = Native.RoundTripStabilityF32(in m, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RoundTripStability", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_round_trip_q</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Complex RoundTripQ(RayMatrix m)
    {
        int code = Native.RoundTripQ(in m, out Complex result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RoundTripQ", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_round_trip_q_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static ComplexF32 RoundTripQ(RayMatrixF32 m)
    {
        int code = Native.RoundTripQF32(in m, out ComplexF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RoundTripQ", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_round_trip_gouy</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double RoundTripGouy(RayMatrix m)
    {
        int code = Native.RoundTripGouy(in m, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RoundTripGouy", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_round_trip_gouy_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float RoundTripGouy(RayMatrixF32 m)
    {
        int code = Native.RoundTripGouyF32(in m, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RoundTripGouy", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_rayleigh_range_m2</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double RayleighRangeM2(double waistRadius, double wavelength, double index, double m2)
    {
        int code = Native.RayleighRangeM2(waistRadius, wavelength, index, m2, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RayleighRangeM2", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_rayleigh_range_m2_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float RayleighRangeM2(float waistRadius, float wavelength, float index, float m2)
    {
        int code = Native.RayleighRangeM2F32(waistRadius, wavelength, index, m2, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("RayleighRangeM2", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_divergence_half_angle_m2</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double DivergenceHalfAngleM2(double waistRadius, double wavelength, double index, double m2)
    {
        int code = Native.DivergenceHalfAngleM2(waistRadius, wavelength, index, m2, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("DivergenceHalfAngleM2", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_divergence_half_angle_m2_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float DivergenceHalfAngleM2(float waistRadius, float wavelength, float index, float m2)
    {
        int code = Native.DivergenceHalfAngleM2F32(waistRadius, wavelength, index, m2, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("DivergenceHalfAngleM2", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_hermite_gauss</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double GouyPhaseHermiteGauss(double rayleighRange, double z, uint m, uint n)
    {
        int code = Native.GouyPhaseHermiteGauss(rayleighRange, z, m, n, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GouyPhaseHermiteGauss", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_hermite_gauss_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float GouyPhaseHermiteGauss(float rayleighRange, float z, uint m, uint n)
    {
        int code = Native.GouyPhaseHermiteGaussF32(rayleighRange, z, m, n, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GouyPhaseHermiteGauss", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_laguerre_gauss</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double GouyPhaseLaguerreGauss(double rayleighRange, double z, uint p, int l)
    {
        int code = Native.GouyPhaseLaguerreGauss(rayleighRange, z, p, l, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GouyPhaseLaguerreGauss", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_gouy_phase_laguerre_gauss_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float GouyPhaseLaguerreGauss(float rayleighRange, float z, uint p, int l)
    {
        int code = Native.GouyPhaseLaguerreGaussF32(rayleighRange, z, p, l, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("GouyPhaseLaguerreGauss", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_matrix_power</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix MatrixPower(RayMatrix m, uint n)
    {
        int code = Native.MatrixPower(in m, n, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("MatrixPower", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_matrix_power_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 MatrixPower(RayMatrixF32 m, uint n)
    {
        int code = Native.MatrixPowerF32(in m, n, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("MatrixPower", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_mirror_spot_radii</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static MirrorSpotRadii MirrorSpotRadii(double length, double curvature1, double curvature2, double wavelength)
    {
        int code = Native.MirrorSpotRadii(length, curvature1, curvature2, wavelength, out double outMirror1, out double outMirror2, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("MirrorSpotRadii", code, detail);
        }

        return new MirrorSpotRadii(outMirror1, outMirror2);
    }

    /// <summary>Calls <c>rm_paraxial_mirror_spot_radii_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static MirrorSpotRadiiF32 MirrorSpotRadii(float length, float curvature1, float curvature2, float wavelength)
    {
        int code = Native.MirrorSpotRadiiF32(length, curvature1, curvature2, wavelength, out float outMirror1, out float outMirror2, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("MirrorSpotRadii", code, detail);
        }

        return new MirrorSpotRadiiF32(outMirror1, outMirror2);
    }

    /// <summary>Calls <c>rm_paraxial_mode_matching_distances</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static ModeMatchingDistances ModeMatchingDistances(double waistIn, double waistOut, double focalLength, double wavelength, double index)
    {
        int code = Native.ModeMatchingDistances(waistIn, waistOut, focalLength, wavelength, index, out double outDistanceIn, out double outDistanceOut, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ModeMatchingDistances", code, detail);
        }

        return new ModeMatchingDistances(outDistanceIn, outDistanceOut);
    }

    /// <summary>Calls <c>rm_paraxial_mode_matching_distances_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static ModeMatchingDistancesF32 ModeMatchingDistances(float waistIn, float waistOut, float focalLength, float wavelength, float index)
    {
        int code = Native.ModeMatchingDistancesF32(waistIn, waistOut, focalLength, wavelength, index, out float outDistanceIn, out float outDistanceOut, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("ModeMatchingDistances", code, detail);
        }

        return new ModeMatchingDistancesF32(outDistanceIn, outDistanceOut);
    }

    /// <summary>Calls <c>rm_paraxial_achromat_powers</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static AchromatPowers AchromatPowers(double power, double abbe1, double abbe2)
    {
        int code = Native.AchromatPowers(power, abbe1, abbe2, out double outPower1, out double outPower2, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("AchromatPowers", code, detail);
        }

        return new AchromatPowers(outPower1, outPower2);
    }

    /// <summary>Calls <c>rm_paraxial_achromat_powers_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static AchromatPowersF32 AchromatPowers(float power, float abbe1, float abbe2)
    {
        int code = Native.AchromatPowersF32(power, abbe1, abbe2, out float outPower1, out float outPower2, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("AchromatPowers", code, detail);
        }

        return new AchromatPowersF32(outPower1, outPower2);
    }

    /// <summary>Calls <c>rm_paraxial_system_seidel</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static SeidelSums SystemSeidel(ReadOnlySpan<double> curvatures, ReadOnlySpan<double> indices, ReadOnlySpan<double> gaps, Ray marginal, Ray chief)
    {
        int code = Native.SystemSeidel(curvatures, (nuint)curvatures.Length, indices, (nuint)indices.Length, gaps, (nuint)gaps.Length, in marginal, in chief, out SeidelSums result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SystemSeidel", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_system_seidel_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static SeidelSumsF32 SystemSeidel(ReadOnlySpan<float> curvatures, ReadOnlySpan<float> indices, ReadOnlySpan<float> gaps, RayF32 marginal, RayF32 chief)
    {
        int code = Native.SystemSeidelF32(curvatures, (nuint)curvatures.Length, indices, (nuint)indices.Length, gaps, (nuint)gaps.Length, in marginal, in chief, out SeidelSumsF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SystemSeidel", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_system_matrix</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrix SystemMatrix(ReadOnlySpan<RayMatrix> elements)
    {
        int code = Native.SystemMatrix(elements, (nuint)elements.Length, out RayMatrix result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SystemMatrix", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_system_matrix_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static RayMatrixF32 SystemMatrix(ReadOnlySpan<RayMatrixF32> elements)
    {
        int code = Native.SystemMatrixF32(elements, (nuint)elements.Length, out RayMatrixF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("SystemMatrix", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_hermite_gauss_amplitude</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Complex HermiteGaussAmplitude(uint l, uint m, double x, double y, double z, double waistRadius, double wavelength, double index)
    {
        int code = Native.HermiteGaussAmplitude(l, m, x, y, z, waistRadius, wavelength, index, out Complex result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("HermiteGaussAmplitude", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_hermite_gauss_amplitude_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static ComplexF32 HermiteGaussAmplitude(uint l, uint m, float x, float y, float z, float waistRadius, float wavelength, float index)
    {
        int code = Native.HermiteGaussAmplitudeF32(l, m, x, y, z, waistRadius, wavelength, index, out ComplexF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("HermiteGaussAmplitude", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_hermite_gauss_intensity</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double HermiteGaussIntensity(uint l, uint m, double x, double y, double z, double waistRadius, double wavelength, double index)
    {
        int code = Native.HermiteGaussIntensity(l, m, x, y, z, waistRadius, wavelength, index, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("HermiteGaussIntensity", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_hermite_gauss_intensity_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float HermiteGaussIntensity(uint l, uint m, float x, float y, float z, float waistRadius, float wavelength, float index)
    {
        int code = Native.HermiteGaussIntensityF32(l, m, x, y, z, waistRadius, wavelength, index, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("HermiteGaussIntensity", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_laguerre_gauss_amplitude</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Complex LaguerreGaussAmplitude(uint p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index)
    {
        int code = Native.LaguerreGaussAmplitude(p, l, r, phi, z, waistRadius, wavelength, index, out Complex result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("LaguerreGaussAmplitude", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_laguerre_gauss_amplitude_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static ComplexF32 LaguerreGaussAmplitude(uint p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index)
    {
        int code = Native.LaguerreGaussAmplitudeF32(p, l, r, phi, z, waistRadius, wavelength, index, out ComplexF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("LaguerreGaussAmplitude", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_laguerre_gauss_intensity</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static double LaguerreGaussIntensity(uint p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index)
    {
        int code = Native.LaguerreGaussIntensity(p, l, r, phi, z, waistRadius, wavelength, index, out double result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("LaguerreGaussIntensity", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_laguerre_gauss_intensity_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static float LaguerreGaussIntensity(uint p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index)
    {
        int code = Native.LaguerreGaussIntensityF32(p, l, r, phi, z, waistRadius, wavelength, index, out float result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("LaguerreGaussIntensity", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_elliptical_gauss_amplitude</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Complex EllipticalGaussAmplitude(double x, double y, double z, double waistX, double waistY, double z0X, double z0Y, double wavelength, double index)
    {
        int code = Native.EllipticalGaussAmplitude(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index, out Complex result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("EllipticalGaussAmplitude", code, detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_paraxial_elliptical_gauss_amplitude_f32</c>. See the user page for the inputs, units and result.</summary>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static ComplexF32 EllipticalGaussAmplitude(float x, float y, float z, float waistX, float waistY, float z0X, float z0Y, float wavelength, float index)
    {
        int code = Native.EllipticalGaussAmplitudeF32(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index, out ComplexF32 result, out ErrorDetail detail);
        if (code != 0)
        {
            throw ParaxialException.From("EllipticalGaussAmplitude", code, detail);
        }

        return result;
    }
}
