namespace RiceMath.Paraxial;

public static partial class Paraxial
{
    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.PropagationPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated Propagation(Measured distance)
    {
        return ParaxialUncertain.PropagationPropagate([distance.Value],
            [distance.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.ThinLensPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated ThinLens(Measured focalLength)
    {
        return ParaxialUncertain.ThinLensPropagate([focalLength.Value],
            [focalLength.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.CurvedMirrorPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated CurvedMirror(Measured curvature)
    {
        return ParaxialUncertain.CurvedMirrorPropagate([curvature.Value],
            [curvature.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.CurvedInterfacePropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated CurvedInterface(Measured curvature, Measured indexBefore, Measured indexAfter)
    {
        return ParaxialUncertain.CurvedInterfacePropagate([curvature.Value, indexBefore.Value, indexAfter.Value],
            [curvature.StdDev, indexBefore.StdDev, indexAfter.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.GrinMediumPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated GrinMedium(Measured length, Measured gradient)
    {
        return ParaxialUncertain.GrinMediumPropagate([length.Value, gradient.Value],
            [length.StdDev, gradient.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.RealTransferPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated RealTransfer(Measured distance, Measured rayHeight, Measured raySlope)
    {
        return ParaxialUncertain.RealTransferPropagate([distance.Value, rayHeight.Value, raySlope.Value],
            [distance.StdDev, rayHeight.StdDev, raySlope.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.RealRefractPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated RealRefract(Measured curvature, Measured indexBefore, Measured indexAfter, Measured rayHeight, Measured raySlope)
    {
        return ParaxialUncertain.RealRefractPropagate([curvature.Value, indexBefore.Value, indexAfter.Value, rayHeight.Value, raySlope.Value],
            [curvature.StdDev, indexBefore.StdDev, indexAfter.StdDev, rayHeight.StdDev, raySlope.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.RayleighRangePropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated RayleighRange(Measured waistRadius, Measured wavelength, Measured index)
    {
        return ParaxialUncertain.RayleighRangePropagate([waistRadius.Value, wavelength.Value, index.Value],
            [waistRadius.StdDev, wavelength.StdDev, index.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.BeamRadiusPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated BeamRadius(Measured waistRadius, Measured rayleighRange, Measured z)
    {
        return ParaxialUncertain.BeamRadiusPropagate([waistRadius.Value, rayleighRange.Value, z.Value],
            [waistRadius.StdDev, rayleighRange.StdDev, z.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.WavefrontCurvaturePropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated WavefrontCurvature(Measured rayleighRange, Measured z)
    {
        return ParaxialUncertain.WavefrontCurvaturePropagate([rayleighRange.Value, z.Value],
            [rayleighRange.StdDev, z.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.GouyPhasePropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated GouyPhase(Measured rayleighRange, Measured z)
    {
        return ParaxialUncertain.GouyPhasePropagate([rayleighRange.Value, z.Value],
            [rayleighRange.StdDev, z.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.DivergenceHalfAnglePropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated DivergenceHalfAngle(Measured waistRadius, Measured wavelength, Measured index)
    {
        return ParaxialUncertain.DivergenceHalfAnglePropagate([waistRadius.Value, wavelength.Value, index.Value],
            [waistRadius.StdDev, wavelength.StdDev, index.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.WaistFromBeamPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated WaistFromBeam(Measured beamRadius, Measured curvature, Measured wavelength, Measured index)
    {
        return ParaxialUncertain.WaistFromBeamPropagate([beamRadius.Value, curvature.Value, wavelength.Value, index.Value],
            [beamRadius.StdDev, curvature.StdDev, wavelength.StdDev, index.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.RayleighRangeM2Propagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated RayleighRangeM2(Measured waistRadius, Measured wavelength, Measured index, Measured m2)
    {
        return ParaxialUncertain.RayleighRangeM2Propagate([waistRadius.Value, wavelength.Value, index.Value, m2.Value],
            [waistRadius.StdDev, wavelength.StdDev, index.StdDev, m2.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.DivergenceHalfAngleM2Propagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated DivergenceHalfAngleM2(Measured waistRadius, Measured wavelength, Measured index, Measured m2)
    {
        return ParaxialUncertain.DivergenceHalfAngleM2Propagate([waistRadius.Value, wavelength.Value, index.Value, m2.Value],
            [waistRadius.StdDev, wavelength.StdDev, index.StdDev, m2.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.GouyPhaseHermiteGaussPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated GouyPhaseHermiteGauss(Measured rayleighRange, Measured z, uint m, uint n)
    {
        return ParaxialUncertain.GouyPhaseHermiteGaussPropagate([rayleighRange.Value, z.Value],
            [rayleighRange.StdDev, z.StdDev], null, m, n);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.GouyPhaseLaguerreGaussPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated GouyPhaseLaguerreGauss(Measured rayleighRange, Measured z, uint p, int l)
    {
        return ParaxialUncertain.GouyPhaseLaguerreGaussPropagate([rayleighRange.Value, z.Value],
            [rayleighRange.StdDev, z.StdDev], null, p, l);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.WaistAfterSystemPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated WaistAfterSystem(Measured mA, Measured mB, Measured mC, Measured mD, Measured waistRadius, Measured waistPosition, Measured wavelength, Measured indexIn, Measured indexOut)
    {
        return ParaxialUncertain.WaistAfterSystemPropagate([mA.Value, mB.Value, mC.Value, mD.Value, waistRadius.Value, waistPosition.Value, wavelength.Value, indexIn.Value, indexOut.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev, waistRadius.StdDev, waistPosition.StdDev, wavelength.StdDev, indexIn.StdDev, indexOut.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.ModeMatchingDistancesPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated ModeMatchingDistances(Measured waistIn, Measured waistOut, Measured focalLength, Measured wavelength, Measured index)
    {
        return ParaxialUncertain.ModeMatchingDistancesPropagate([waistIn.Value, waistOut.Value, focalLength.Value, wavelength.Value, index.Value],
            [waistIn.StdDev, waistOut.StdDev, focalLength.StdDev, wavelength.StdDev, index.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.SystemImagePropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated SystemImage(Measured mA, Measured mB, Measured mC, Measured mD, Measured objectDistance)
    {
        return ParaxialUncertain.SystemImagePropagate([mA.Value, mB.Value, mC.Value, mD.Value, objectDistance.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev, objectDistance.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.CardinalPointsPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated CardinalPoints(Measured mA, Measured mB, Measured mC, Measured mD, Measured indexIn, Measured indexOut)
    {
        return ParaxialUncertain.CardinalPointsPropagate([mA.Value, mB.Value, mC.Value, mD.Value, indexIn.Value, indexOut.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev, indexIn.StdDev, indexOut.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.MatrixFromCardinalPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated MatrixFromCardinal(Measured power, Measured frontPrincipalPoint, Measured backPrincipalPoint, Measured indexIn, Measured indexOut)
    {
        return ParaxialUncertain.MatrixFromCardinalPropagate([power.Value, frontPrincipalPoint.Value, backPrincipalPoint.Value, indexIn.Value, indexOut.Value],
            [power.StdDev, frontPrincipalPoint.StdDev, backPrincipalPoint.StdDev, indexIn.StdDev, indexOut.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.GParameterPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated GParameter(Measured length, Measured curvature)
    {
        return ParaxialUncertain.GParameterPropagate([length.Value, curvature.Value],
            [length.StdDev, curvature.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.GouyPhaseOnePassPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated GouyPhaseOnePass(Measured length, Measured curvature1, Measured curvature2)
    {
        return ParaxialUncertain.GouyPhaseOnePassPropagate([length.Value, curvature1.Value, curvature2.Value],
            [length.StdDev, curvature1.StdDev, curvature2.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.CavityWaistPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated CavityWaist(Measured length, Measured curvature1, Measured curvature2, Measured wavelength)
    {
        return ParaxialUncertain.CavityWaistPropagate([length.Value, curvature1.Value, curvature2.Value, wavelength.Value],
            [length.StdDev, curvature1.StdDev, curvature2.StdDev, wavelength.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.MirrorSpotRadiiPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated MirrorSpotRadii(Measured length, Measured curvature1, Measured curvature2, Measured wavelength)
    {
        return ParaxialUncertain.MirrorSpotRadiiPropagate([length.Value, curvature1.Value, curvature2.Value, wavelength.Value],
            [length.StdDev, curvature1.StdDev, curvature2.StdDev, wavelength.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.ThickLensMatrixPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated ThickLensMatrix(Measured curvature1, Measured curvature2, Measured thickness, Measured lensIndex, Measured mediumIndex)
    {
        return ParaxialUncertain.ThickLensMatrixPropagate([curvature1.Value, curvature2.Value, thickness.Value, lensIndex.Value, mediumIndex.Value],
            [curvature1.StdDev, curvature2.StdDev, thickness.StdDev, lensIndex.StdDev, mediumIndex.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.ThickLensFocalLengthPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated ThickLensFocalLength(Measured curvature1, Measured curvature2, Measured thickness, Measured lensIndex, Measured mediumIndex)
    {
        return ParaxialUncertain.ThickLensFocalLengthPropagate([curvature1.Value, curvature2.Value, thickness.Value, lensIndex.Value, mediumIndex.Value],
            [curvature1.StdDev, curvature2.StdDev, thickness.StdDev, lensIndex.StdDev, mediumIndex.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.ThinLensImagePropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated ThinLensImage(Measured focalLength, Measured objectDistance)
    {
        return ParaxialUncertain.ThinLensImagePropagate([focalLength.Value, objectDistance.Value],
            [focalLength.StdDev, objectDistance.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.AbbeNumberPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated AbbeNumber(Measured indexD, Measured indexF, Measured indexC)
    {
        return ParaxialUncertain.AbbeNumberPropagate([indexD.Value, indexF.Value, indexC.Value],
            [indexD.StdDev, indexF.StdDev, indexC.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.PartialDispersionPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated PartialDispersion(Measured indexShort, Measured indexLong, Measured indexF, Measured indexC)
    {
        return ParaxialUncertain.PartialDispersionPropagate([indexShort.Value, indexLong.Value, indexF.Value, indexC.Value],
            [indexShort.StdDev, indexLong.StdDev, indexF.StdDev, indexC.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.AxialColourPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated AxialColour(Measured focalLength, Measured abbe)
    {
        return ParaxialUncertain.AxialColourPropagate([focalLength.Value, abbe.Value],
            [focalLength.StdDev, abbe.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.AchromatPowersPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated AchromatPowers(Measured power, Measured abbe1, Measured abbe2)
    {
        return ParaxialUncertain.AchromatPowersPropagate([power.Value, abbe1.Value, abbe2.Value],
            [power.StdDev, abbe1.StdDev, abbe2.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.SecondarySpectrumPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated SecondarySpectrum(Measured focalLength, Measured partial1, Measured abbe1, Measured partial2, Measured abbe2)
    {
        return ParaxialUncertain.SecondarySpectrumPropagate([focalLength.Value, partial1.Value, abbe1.Value, partial2.Value, abbe2.Value],
            [focalLength.StdDev, partial1.StdDev, abbe1.StdDev, partial2.StdDev, abbe2.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.SurfaceSeidelPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated SurfaceSeidel(Measured curvature, Measured indexBefore, Measured indexAfter, Measured marginalHeight, Measured marginalSlope, Measured chiefHeight, Measured chiefSlope)
    {
        return ParaxialUncertain.SurfaceSeidelPropagate([curvature.Value, indexBefore.Value, indexAfter.Value, marginalHeight.Value, marginalSlope.Value, chiefHeight.Value, chiefSlope.Value],
            [curvature.StdDev, indexBefore.StdDev, indexAfter.StdDev, marginalHeight.StdDev, marginalSlope.StdDev, chiefHeight.StdDev, chiefSlope.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.StopShiftSeidelPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated StopShiftSeidel(Measured sumsSpherical, Measured sumsComa, Measured sumsAstigmatism, Measured sumsPetzval, Measured sumsDistortion, Measured e)
    {
        return ParaxialUncertain.StopShiftSeidelPropagate([sumsSpherical.Value, sumsComa.Value, sumsAstigmatism.Value, sumsPetzval.Value, sumsDistortion.Value, e.Value],
            [sumsSpherical.StdDev, sumsComa.StdDev, sumsAstigmatism.StdDev, sumsPetzval.StdDev, sumsDistortion.StdDev, e.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.ThinLensSeidelPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated ThinLensSeidel(Measured power, Measured lensIndex, Measured shape, Measured position, Measured height, Measured lagrange)
    {
        return ParaxialUncertain.ThinLensSeidelPropagate([power.Value, lensIndex.Value, shape.Value, position.Value, height.Value, lagrange.Value],
            [power.StdDev, lensIndex.StdDev, shape.StdDev, position.StdDev, height.StdDev, lagrange.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.BestFormShapePropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated BestFormShape(Measured lensIndex, Measured position)
    {
        return ParaxialUncertain.BestFormShapePropagate([lensIndex.Value, position.Value],
            [lensIndex.StdDev, position.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.ComposePropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated Compose(Measured secondA, Measured secondB, Measured secondC, Measured secondD, Measured firstA, Measured firstB, Measured firstC, Measured firstD)
    {
        return ParaxialUncertain.ComposePropagate([secondA.Value, secondB.Value, secondC.Value, secondD.Value, firstA.Value, firstB.Value, firstC.Value, firstD.Value],
            [secondA.StdDev, secondB.StdDev, secondC.StdDev, secondD.StdDev, firstA.StdDev, firstB.StdDev, firstC.StdDev, firstD.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.TraceRayPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated TraceRay(Measured mA, Measured mB, Measured mC, Measured mD, Measured rayHeight, Measured raySlope)
    {
        return ParaxialUncertain.TraceRayPropagate([mA.Value, mB.Value, mC.Value, mD.Value, rayHeight.Value, raySlope.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev, rayHeight.StdDev, raySlope.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.DeterminantPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated Determinant(Measured mA, Measured mB, Measured mC, Measured mD)
    {
        return ParaxialUncertain.DeterminantPropagate([mA.Value, mB.Value, mC.Value, mD.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.MatrixPowerPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated MatrixPower(Measured mA, Measured mB, Measured mC, Measured mD, uint n)
    {
        return ParaxialUncertain.MatrixPowerPropagate([mA.Value, mB.Value, mC.Value, mD.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev], null, n);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.TransformQPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated TransformQ(Measured mA, Measured mB, Measured mC, Measured mD, Measured qRe, Measured qIm)
    {
        return ParaxialUncertain.TransformQPropagate([mA.Value, mB.Value, mC.Value, mD.Value, qRe.Value, qIm.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev, qRe.StdDev, qIm.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.ModeOverlapPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated ModeOverlap(Measured q1Re, Measured q1Im, Measured q2Re, Measured q2Im)
    {
        return ParaxialUncertain.ModeOverlapPropagate([q1Re.Value, q1Im.Value, q2Re.Value, q2Im.Value],
            [q1Re.StdDev, q1Im.StdDev, q2Re.StdDev, q2Im.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.RoundTripQPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated RoundTripQ(Measured mA, Measured mB, Measured mC, Measured mD)
    {
        return ParaxialUncertain.RoundTripQPropagate([mA.Value, mB.Value, mC.Value, mD.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.RoundTripGouyPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated RoundTripGouy(Measured mA, Measured mB, Measured mC, Measured mD)
    {
        return ParaxialUncertain.RoundTripGouyPropagate([mA.Value, mB.Value, mC.Value, mD.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev], null);
    }

    /// <summary>The call with numbers that have an uncertainty, one
    /// <see cref="Measured"/> for each real input, in the order of the plain
    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls
    /// <c>ParaxialUncertain.RoundTripStabilityPropagate</c>.</summary>
    /// <returns>The outputs, their standard deviations, the gradient and the warnings.
    /// </returns>
    /// <exception cref="ParaxialException">The library rejects the input.</exception>
    public static Propagated RoundTripStability(Measured mA, Measured mB, Measured mC, Measured mD)
    {
        return ParaxialUncertain.RoundTripStabilityPropagate([mA.Value, mB.Value, mC.Value, mD.Value],
            [mA.StdDev, mB.StdDev, mC.StdDev, mD.StdDev], null);
    }
}
