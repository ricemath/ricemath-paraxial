namespace RiceMath.Paraxial;

/// <summary>A result of the library, in the double form.</summary>
/// <param name="A">Height per height.</param>
/// <param name="B">Height per slope (length).</param>
/// <param name="C">Slope per height (inverse length).</param>
/// <param name="D">Slope per slope.</param>
public readonly record struct RayMatrix(double A, double B, double C, double D);

/// <summary>A result of the library, in the float form.</summary>
/// <param name="A">Height per height.</param>
/// <param name="B">Height per slope (length).</param>
/// <param name="C">Slope per height (inverse length).</param>
/// <param name="D">Slope per slope.</param>
public readonly record struct RayMatrixF32(float A, float B, float C, float D);

/// <summary>A result of the library, in the double form.</summary>
/// <param name="Height">Height (length).</param>
/// <param name="Slope">Slope in the medium (dimensionless).</param>
public readonly record struct Ray(double Height, double Slope);

/// <summary>A result of the library, in the float form.</summary>
/// <param name="Height">Height (length).</param>
/// <param name="Slope">Slope in the medium (dimensionless).</param>
public readonly record struct RayF32(float Height, float Slope);

/// <summary>A result of the library, in the double form.</summary>
/// <param name="Re">Real component.</param>
/// <param name="Im">Imaginary component.</param>
public readonly record struct Complex(double Re, double Im);

/// <summary>A result of the library, in the float form.</summary>
/// <param name="Re">Real component.</param>
/// <param name="Im">Imaginary component.</param>
public readonly record struct ComplexF32(float Re, float Im);

/// <summary>A result of the library, in the double form.</summary>
/// <param name="Radius">Waist radius (length).</param>
/// <param name="Position">Signed position relative to the reference plane (length).</param>
public readonly record struct Waist(double Radius, double Position);

/// <summary>A result of the library, in the float form.</summary>
/// <param name="Radius">Waist radius (length).</param>
/// <param name="Position">Signed position relative to the reference plane (length).</param>
public readonly record struct WaistF32(float Radius, float Position);

/// <summary>A result of the library, in the double form.</summary>
/// <param name="Distance">Image distance (length), negative for a virtual image.</param>
/// <param name="Magnification">Transverse magnification (dimensionless).</param>
public readonly record struct Image(double Distance, double Magnification);

/// <summary>A result of the library, in the float form.</summary>
/// <param name="Distance">Image distance (length), negative for a virtual image.</param>
/// <param name="Magnification">Transverse magnification (dimensionless).</param>
public readonly record struct ImageF32(float Distance, float Magnification);

/// <summary>A result of the library, in the double form.</summary>
/// <param name="Power">Power (inverse length).</param>
/// <param name="FrontFocalPoint">Front focal point from the input plane (length).</param>
/// <param name="BackFocalPoint">Back focal point from the output plane (length).</param>
/// <param name="FrontPrincipalPoint">Front principal point from the input plane (length).</param>
/// <param name="BackPrincipalPoint">Back principal point from the output plane (length).</param>
/// <param name="FrontNodalPoint">Front nodal point from the input plane (length).</param>
/// <param name="BackNodalPoint">Back nodal point from the output plane (length).</param>
public readonly record struct CardinalPointsResult(double Power, double FrontFocalPoint, double BackFocalPoint, double FrontPrincipalPoint, double BackPrincipalPoint, double FrontNodalPoint, double BackNodalPoint);

/// <summary>A result of the library, in the float form.</summary>
/// <param name="Power">Power (inverse length).</param>
/// <param name="FrontFocalPoint">Front focal point from the input plane (length).</param>
/// <param name="BackFocalPoint">Back focal point from the output plane (length).</param>
/// <param name="FrontPrincipalPoint">Front principal point from the input plane (length).</param>
/// <param name="BackPrincipalPoint">Back principal point from the output plane (length).</param>
/// <param name="FrontNodalPoint">Front nodal point from the input plane (length).</param>
/// <param name="BackNodalPoint">Back nodal point from the output plane (length).</param>
public readonly record struct CardinalPointsResultF32(float Power, float FrontFocalPoint, float BackFocalPoint, float FrontPrincipalPoint, float BackPrincipalPoint, float FrontNodalPoint, float BackNodalPoint);

/// <summary>A result of the library, in the double form.</summary>
/// <param name="Spherical">Spherical aberration.</param>
/// <param name="Coma">Coma.</param>
/// <param name="Astigmatism">Astigmatism.</param>
/// <param name="Petzval">Petzval curvature of field.</param>
/// <param name="Distortion">Distortion.</param>
public readonly record struct SeidelSums(double Spherical, double Coma, double Astigmatism, double Petzval, double Distortion);

/// <summary>A result of the library, in the float form.</summary>
/// <param name="Spherical">Spherical aberration.</param>
/// <param name="Coma">Coma.</param>
/// <param name="Astigmatism">Astigmatism.</param>
/// <param name="Petzval">Petzval curvature of field.</param>
/// <param name="Distortion">Distortion.</param>
public readonly record struct SeidelSumsF32(float Spherical, float Coma, float Astigmatism, float Petzval, float Distortion);

/// <summary>The two results of <c>MirrorSpotRadii</c>.</summary>
/// <param name="Mirror1">One of the two results.</param>
/// <param name="Mirror2">One of the two results.</param>
public readonly record struct MirrorSpotRadii(double Mirror1, double Mirror2);

/// <summary>The two results of <c>MirrorSpotRadii</c>.</summary>
/// <param name="Mirror1">One of the two results.</param>
/// <param name="Mirror2">One of the two results.</param>
public readonly record struct MirrorSpotRadiiF32(float Mirror1, float Mirror2);

/// <summary>The two results of <c>ModeMatchingDistances</c>.</summary>
/// <param name="DistanceIn">One of the two results.</param>
/// <param name="DistanceOut">One of the two results.</param>
public readonly record struct ModeMatchingDistances(double DistanceIn, double DistanceOut);

/// <summary>The two results of <c>ModeMatchingDistances</c>.</summary>
/// <param name="DistanceIn">One of the two results.</param>
/// <param name="DistanceOut">One of the two results.</param>
public readonly record struct ModeMatchingDistancesF32(float DistanceIn, float DistanceOut);

/// <summary>The two results of <c>AchromatPowers</c>.</summary>
/// <param name="Power1">One of the two results.</param>
/// <param name="Power2">One of the two results.</param>
public readonly record struct AchromatPowers(double Power1, double Power2);

/// <summary>The two results of <c>AchromatPowers</c>.</summary>
/// <param name="Power1">One of the two results.</param>
/// <param name="Power2">One of the two results.</param>
public readonly record struct AchromatPowersF32(float Power1, float Power2);
