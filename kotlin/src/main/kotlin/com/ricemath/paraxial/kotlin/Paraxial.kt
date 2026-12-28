// DO NOT EDIT. This file is made by tools/gen_kotlin.py.
// Change the Java source or the generator, then run the generator again.
package com.ricemath.paraxial.kotlin

import com.ricemath.paraxial.Paraxial as JavaParaxial

/** Kotlin layer over the Java class `Paraxial`. It does no calculation. */
object Paraxial {
    /**
     * Gives the version of the C library.
     * @return the version text
     */
    fun version(): String =
        JavaParaxial.version()

    /**
     * Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.
     * @param distance length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.
     * @return A ray matrix.
     */
    fun propagation(distance: Double): RayMatrix =
        JavaParaxial.propagation(distance)

    /**
     * Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.
     * @param distance length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.
     * @return A ray matrix.
     */
    fun propagation(distance: Float): RayMatrixF32 =
        JavaParaxial.propagation(distance)

    /**
     * Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.
     * @param focalLength focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.
     * @return A ray matrix.
     */
    fun thinLens(focalLength: Double): RayMatrix =
        JavaParaxial.thinLens(focalLength)

    /**
     * Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.
     * @param focalLength focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.
     * @return A ray matrix.
     */
    fun thinLens(focalLength: Float): RayMatrixF32 =
        JavaParaxial.thinLens(focalLength)

    /**
     * Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.
     * @param curvature one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.
     * @return A ray matrix.
     */
    fun curvedMirror(curvature: Double): RayMatrix =
        JavaParaxial.curvedMirror(curvature)

    /**
     * Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.
     * @param curvature one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.
     * @return A ray matrix.
     */
    fun curvedMirror(curvature: Float): RayMatrixF32 =
        JavaParaxial.curvedMirror(curvature)

    /**
     * Gives the matrix for one curved surface between two materials. Use it for one face of a lens.
     * @param curvature one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat.
     * @param indexBefore refractive index in front of the surface, above 0.
     * @param indexAfter refractive index behind the surface, above 0.
     * @return A ray matrix.
     */
    fun curvedInterface(curvature: Double, indexBefore: Double, indexAfter: Double): RayMatrix =
        JavaParaxial.curvedInterface(curvature, indexBefore, indexAfter)

    /**
     * Gives the matrix for one curved surface between two materials. Use it for one face of a lens.
     * @param curvature one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat.
     * @param indexBefore refractive index in front of the surface, above 0.
     * @param indexAfter refractive index behind the surface, above 0.
     * @return A ray matrix.
     */
    fun curvedInterface(curvature: Float, indexBefore: Float, indexAfter: Float): RayMatrixF32 =
        JavaParaxial.curvedInterface(curvature, indexBefore, indexAfter)

    /**
     * Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.
     * @param second the matrix of the part that light meets second.
     * @param first the matrix of the part that light meets first. All elements are finite.
     * @return A ray matrix.
     */
    fun compose(second: RayMatrix, first: RayMatrix): RayMatrix =
        JavaParaxial.compose(second, first)

    /**
     * Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.
     * @param second the matrix of the part that light meets second.
     * @param first the matrix of the part that light meets first. All elements are finite.
     * @return A ray matrix.
     */
    fun compose(second: RayMatrixF32, first: RayMatrixF32): RayMatrixF32 =
        JavaParaxial.compose(second, first)

    /**
     * Follows one ray through a system. Use it to find the height and slope of a ray after the system.
     * @param m the system matrix, with finite elements.
     * @param ray the start height, in your length unit, and the start slope, in radians. Both are finite.
     * @return A ray with the new height and slope.
     */
    fun traceRay(m: RayMatrix, ray: Ray): Ray =
        JavaParaxial.traceRay(m, ray)

    /**
     * Follows one ray through a system. Use it to find the height and slope of a ray after the system.
     * @param m the system matrix, with finite elements.
     * @param ray the start height, in your length unit, and the start slope, in radians. Both are finite.
     * @return A ray with the new height and slope.
     */
    fun traceRay(m: RayMatrixF32, ray: RayF32): RayF32 =
        JavaParaxial.traceRay(m, ray)

    /**
     * Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.
     * @param m a matrix with finite elements.
     * @return One number.
     */
    fun determinant(m: RayMatrix): Double =
        JavaParaxial.determinant(m)

    /**
     * Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.
     * @param m a matrix with finite elements.
     * @return One number.
     */
    fun determinant(m: RayMatrixF32): Float =
        JavaParaxial.determinant(m)

    /**
     * Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.
     * Default values: index = 1.0.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index of the medium. Finite and above 0.
     * @return The Rayleigh range, in your length unit.
     */
    fun rayleighRange(waistRadius: Double, wavelength: Double, index: Double = 1.0): Double =
        JavaParaxial.rayleighRange(waistRadius, wavelength, index)

    /**
     * Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.
     * Default values: index = 1.0f.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index of the medium. Finite and above 0.
     * @return The Rayleigh range, in your length unit.
     */
    fun rayleighRange(waistRadius: Float, wavelength: Float, index: Float = 1.0f): Float =
        JavaParaxial.rayleighRange(waistRadius, wavelength, index)

    /**
     * Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.
     * @param waistRadius radius at the waist, in your length unit. Finite and above 0.
     * @param rayleighRange the Rayleigh range, in the same unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite. Positive is after the waist.
     * @return The beam radius at `z`, in your length unit.
     */
    fun beamRadius(waistRadius: Double, rayleighRange: Double, z: Double): Double =
        JavaParaxial.beamRadius(waistRadius, rayleighRange, z)

    /**
     * Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.
     * @param waistRadius radius at the waist, in your length unit. Finite and above 0.
     * @param rayleighRange the Rayleigh range, in the same unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite. Positive is after the waist.
     * @return The beam radius at `z`, in your length unit.
     */
    fun beamRadius(waistRadius: Float, rayleighRange: Float, z: Float): Float =
        JavaParaxial.beamRadius(waistRadius, rayleighRange, z)

    /**
     * Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @return The curvature, in 1 per your length unit. It is 0 at the waist.
     */
    fun wavefrontCurvature(rayleighRange: Double, z: Double): Double =
        JavaParaxial.wavefrontCurvature(rayleighRange, z)

    /**
     * Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @return The curvature, in 1 per your length unit. It is 0 at the waist.
     */
    fun wavefrontCurvature(rayleighRange: Float, z: Float): Float =
        JavaParaxial.wavefrontCurvature(rayleighRange, z)

    /**
     * Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @return The phase, in radians.
     */
    fun gouyPhase(rayleighRange: Double, z: Double): Double =
        JavaParaxial.gouyPhase(rayleighRange, z)

    /**
     * Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @return The phase, in radians.
     */
    fun gouyPhase(rayleighRange: Float, z: Float): Float =
        JavaParaxial.gouyPhase(rayleighRange, z)

    /**
     * Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.
     * Default values: index = 1.0.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @return The half angle, in radians.
     */
    fun divergenceHalfAngle(waistRadius: Double, wavelength: Double, index: Double = 1.0): Double =
        JavaParaxial.divergenceHalfAngle(waistRadius, wavelength, index)

    /**
     * Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.
     * Default values: index = 1.0f.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @return The half angle, in radians.
     */
    fun divergenceHalfAngle(waistRadius: Float, wavelength: Float, index: Float = 1.0f): Float =
        JavaParaxial.divergenceHalfAngle(waistRadius, wavelength, index)

    /**
     * Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.
     * Default values: index = 1.0.
     * @param beamRadius radius at the measured place, in your length unit. Finite and above 0.
     * @param curvature wave front curvature there, in 1 per your length unit. Finite.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @return A waist: its radius and its distance from the measured place.
     */
    fun waistFromBeam(beamRadius: Double, curvature: Double, wavelength: Double, index: Double = 1.0): Waist =
        JavaParaxial.waistFromBeam(beamRadius, curvature, wavelength, index)

    /**
     * Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.
     * Default values: index = 1.0f.
     * @param beamRadius radius at the measured place, in your length unit. Finite and above 0.
     * @param curvature wave front curvature there, in 1 per your length unit. Finite.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @return A waist: its radius and its distance from the measured place.
     */
    fun waistFromBeam(beamRadius: Float, curvature: Float, wavelength: Float, index: Float = 1.0f): WaistF32 =
        JavaParaxial.waistFromBeam(beamRadius, curvature, wavelength, index)

    /**
     * Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.
     * @param m the system matrix. All elements are finite.
     * @param q the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.
     * @return The q parameter after the system.
     */
    fun transformQ(m: RayMatrix, q: Complex): Complex =
        JavaParaxial.transformQ(m, q)

    /**
     * Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.
     * @param m the system matrix. All elements are finite.
     * @param q the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.
     * @return The q parameter after the system.
     */
    fun transformQ(m: RayMatrixF32, q: ComplexF32): ComplexF32 =
        JavaParaxial.transformQ(m, q)

    /**
     * Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.
     * Default values: indexIn = 1.0, indexOut = 1.0.
     * @param m the system matrix. All elements are finite.
     * @param waist the waist before the system: its radius and its position.
     * @param wavelength vacuum wavelength, in your length unit. Finite and above 0.
     * @param indexIn index before the system, above 0.
     * @param indexOut index after the system, above 0.
     * @return The new waist: its radius and its position.
     */
    fun waistAfterSystem(m: RayMatrix, waist: Waist, wavelength: Double, indexIn: Double = 1.0, indexOut: Double = 1.0): Waist =
        JavaParaxial.waistAfterSystem(m, waist, wavelength, indexIn, indexOut)

    /**
     * Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.
     * Default values: indexIn = 1.0f, indexOut = 1.0f.
     * @param m the system matrix. All elements are finite.
     * @param waist the waist before the system: its radius and its position.
     * @param wavelength vacuum wavelength, in your length unit. Finite and above 0.
     * @param indexIn index before the system, above 0.
     * @param indexOut index after the system, above 0.
     * @return The new waist: its radius and its position.
     */
    fun waistAfterSystem(m: RayMatrixF32, waist: WaistF32, wavelength: Float, indexIn: Float = 1.0f, indexOut: Float = 1.0f): WaistF32 =
        JavaParaxial.waistAfterSystem(m, waist, wavelength, indexIn, indexOut)

    /**
     * Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature mirror curvature, in 1 per your length unit. Finite.
     * @return The g number.
     */
    fun gParameter(length: Double, curvature: Double): Double =
        JavaParaxial.gParameter(length, curvature)

    /**
     * Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature mirror curvature, in 1 per your length unit. Finite.
     * @return The g number.
     */
    fun gParameter(length: Float, curvature: Float): Float =
        JavaParaxial.gParameter(length, curvature)

    /**
     * Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @param wavelength wavelength in the cavity, in the same length unit. Finite and above 0.
     * @return A waist: its radius and its distance from the first mirror.
     */
    fun cavityWaist(length: Double, curvature1: Double, curvature2: Double, wavelength: Double): Waist =
        JavaParaxial.cavityWaist(length, curvature1, curvature2, wavelength)

    /**
     * Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @param wavelength wavelength in the cavity, in the same length unit. Finite and above 0.
     * @return A waist: its radius and its distance from the first mirror.
     */
    fun cavityWaist(length: Float, curvature1: Float, curvature2: Float, wavelength: Float): WaistF32 =
        JavaParaxial.cavityWaist(length, curvature1, curvature2, wavelength)

    /**
     * Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @return The phase, in radians.
     */
    fun gouyPhaseOnePass(length: Double, curvature1: Double, curvature2: Double): Double =
        JavaParaxial.gouyPhaseOnePass(length, curvature1, curvature2)

    /**
     * Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @return The phase, in radians.
     */
    fun gouyPhaseOnePass(length: Float, curvature1: Float, curvature2: Float): Float =
        JavaParaxial.gouyPhaseOnePass(length, curvature1, curvature2)

    /**
     * Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.
     * Default values: mediumIndex = 1.0.
     * @param curvature1 curvature of the first face, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second face, in 1 per your length unit. Finite.
     * @param thickness thickness on the axis, in your length unit. Finite.
     * @param lensIndex index of the glass, above 0.
     * @param mediumIndex index around the lens, above 0.
     * @return A ray matrix.
     */
    fun thickLensMatrix(curvature1: Double, curvature2: Double, thickness: Double, lensIndex: Double, mediumIndex: Double = 1.0): RayMatrix =
        JavaParaxial.thickLensMatrix(curvature1, curvature2, thickness, lensIndex, mediumIndex)

    /**
     * Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.
     * Default values: mediumIndex = 1.0f.
     * @param curvature1 curvature of the first face, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second face, in 1 per your length unit. Finite.
     * @param thickness thickness on the axis, in your length unit. Finite.
     * @param lensIndex index of the glass, above 0.
     * @param mediumIndex index around the lens, above 0.
     * @return A ray matrix.
     */
    fun thickLensMatrix(curvature1: Float, curvature2: Float, thickness: Float, lensIndex: Float, mediumIndex: Float = 1.0f): RayMatrixF32 =
        JavaParaxial.thickLensMatrix(curvature1, curvature2, thickness, lensIndex, mediumIndex)

    /**
     * Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.
     * Default values: mediumIndex = 1.0.
     * @param curvature1 curvature of the first face, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second face, in 1 per your length unit. Finite.
     * @param thickness thickness on the axis, in your length unit. Finite.
     * @param lensIndex index of the glass, above 0.
     * @param mediumIndex index around the lens, above 0.
     * @return The focal length, in your length unit.
     */
    fun thickLensFocalLength(curvature1: Double, curvature2: Double, thickness: Double, lensIndex: Double, mediumIndex: Double = 1.0): Double =
        JavaParaxial.thickLensFocalLength(curvature1, curvature2, thickness, lensIndex, mediumIndex)

    /**
     * Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.
     * Default values: mediumIndex = 1.0f.
     * @param curvature1 curvature of the first face, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second face, in 1 per your length unit. Finite.
     * @param thickness thickness on the axis, in your length unit. Finite.
     * @param lensIndex index of the glass, above 0.
     * @param mediumIndex index around the lens, above 0.
     * @return The focal length, in your length unit.
     */
    fun thickLensFocalLength(curvature1: Float, curvature2: Float, thickness: Float, lensIndex: Float, mediumIndex: Float = 1.0f): Float =
        JavaParaxial.thickLensFocalLength(curvature1, curvature2, thickness, lensIndex, mediumIndex)

    /**
     * Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.
     * @param focalLength focal length, in your length unit. Finite and not 0.
     * @param objectDistance distance from the object to the lens, in the same unit. Finite.
     * @return An image: its distance behind the lens and its magnification.
     */
    fun thinLensImage(focalLength: Double, objectDistance: Double): Image =
        JavaParaxial.thinLensImage(focalLength, objectDistance)

    /**
     * Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.
     * @param focalLength focal length, in your length unit. Finite and not 0.
     * @param objectDistance distance from the object to the lens, in the same unit. Finite.
     * @return An image: its distance behind the lens and its magnification.
     */
    fun thinLensImage(focalLength: Float, objectDistance: Float): ImageF32 =
        JavaParaxial.thinLensImage(focalLength, objectDistance)

    /**
     * Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.
     * Default values: indexIn = 1.0, indexOut = 1.0.
     * @param m the system matrix. All elements are finite.
     * @param indexIn index in front of the system. Finite and above 0.
     * @param indexOut index behind the system. Finite and above 0.
     * @return The power and the places of the focal, principal and nodal points.
     */
    fun cardinalPoints(m: RayMatrix, indexIn: Double = 1.0, indexOut: Double = 1.0): CardinalPoints =
        JavaParaxial.cardinalPoints(m, indexIn, indexOut)

    /**
     * Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.
     * Default values: indexIn = 1.0f, indexOut = 1.0f.
     * @param m the system matrix. All elements are finite.
     * @param indexIn index in front of the system. Finite and above 0.
     * @param indexOut index behind the system. Finite and above 0.
     * @return The power and the places of the focal, principal and nodal points.
     */
    fun cardinalPoints(m: RayMatrixF32, indexIn: Float = 1.0f, indexOut: Float = 1.0f): CardinalPointsF32 =
        JavaParaxial.cardinalPoints(m, indexIn, indexOut)

    /**
     * Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.
     * @param curvature curvature of the surface, in 1 per your length unit. Finite.
     * @param indexBefore index before the surface, above 0.
     * @param indexAfter index after the surface, above 0.
     * @param marginal the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite.
     * @param chief the chief ray (a ray through the centre of the opening), as height and slope. Finite.
     * @return The five Seidel sums for the surface.
     */
    fun surfaceSeidel(curvature: Double, indexBefore: Double, indexAfter: Double, marginal: Ray, chief: Ray): SeidelSums =
        JavaParaxial.surfaceSeidel(curvature, indexBefore, indexAfter, marginal, chief)

    /**
     * Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.
     * @param curvature curvature of the surface, in 1 per your length unit. Finite.
     * @param indexBefore index before the surface, above 0.
     * @param indexAfter index after the surface, above 0.
     * @param marginal the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite.
     * @param chief the chief ray (a ray through the centre of the opening), as height and slope. Finite.
     * @return The five Seidel sums for the surface.
     */
    fun surfaceSeidel(curvature: Float, indexBefore: Float, indexAfter: Float, marginal: RayF32, chief: RayF32): SeidelSumsF32 =
        JavaParaxial.surfaceSeidel(curvature, indexBefore, indexAfter, marginal, chief)

    /**
     * Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.
     * @param length length of the rod, in your length unit. Finite.
     * @param gradient strength of the index change, in 1 per your length unit. Finite.
     * @return A ray matrix.
     */
    fun grinMedium(length: Double, gradient: Double): RayMatrix =
        JavaParaxial.grinMedium(length, gradient)

    /**
     * Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.
     * @param length length of the rod, in your length unit. Finite.
     * @param gradient strength of the index change, in 1 per your length unit. Finite.
     * @return A ray matrix.
     */
    fun grinMedium(length: Float, gradient: Float): RayMatrixF32 =
        JavaParaxial.grinMedium(length, gradient)

    /**
     * Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.
     * @param curvature one divided by the radius, in 1 per your length unit. Finite.
     * @param indexBefore index before the surface, above 0.
     * @param indexAfter index after the surface, above 0.
     * @param ray the height and the tangent of the slope angle. Both are finite.
     * @return A ray after the surface.
     */
    fun realRefract(curvature: Double, indexBefore: Double, indexAfter: Double, ray: Ray): Ray =
        JavaParaxial.realRefract(curvature, indexBefore, indexAfter, ray)

    /**
     * Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.
     * @param curvature one divided by the radius, in 1 per your length unit. Finite.
     * @param indexBefore index before the surface, above 0.
     * @param indexAfter index after the surface, above 0.
     * @param ray the height and the tangent of the slope angle. Both are finite.
     * @return A ray after the surface.
     */
    fun realRefract(curvature: Float, indexBefore: Float, indexAfter: Float, ray: RayF32): RayF32 =
        JavaParaxial.realRefract(curvature, indexBefore, indexAfter, ray)

    /**
     * Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.
     * @param distance length of the gap, in your length unit. Finite.
     * @param ray the height and the tangent of the slope angle. Both are finite.
     * @return A ray at the end of the gap.
     */
    fun realTransfer(distance: Double, ray: Ray): Ray =
        JavaParaxial.realTransfer(distance, ray)

    /**
     * Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.
     * @param distance length of the gap, in your length unit. Finite.
     * @param ray the height and the tangent of the slope angle. Both are finite.
     * @return A ray at the end of the gap.
     */
    fun realTransfer(distance: Float, ray: RayF32): RayF32 =
        JavaParaxial.realTransfer(distance, ray)

    /**
     * Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.
     * @param indexD index at the yellow d line. Finite and above 0.
     * @param indexF index at the blue F line. Finite and above 0.
     * @param indexC index at the red C line. Finite and above 0, and not equal to `index_f`.
     * @return The Abbe number. A high number means little colour spread.
     */
    fun abbeNumber(indexD: Double, indexF: Double, indexC: Double): Double =
        JavaParaxial.abbeNumber(indexD, indexF, indexC)

    /**
     * Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.
     * @param indexD index at the yellow d line. Finite and above 0.
     * @param indexF index at the blue F line. Finite and above 0.
     * @param indexC index at the red C line. Finite and above 0, and not equal to `index_f`.
     * @return The Abbe number. A high number means little colour spread.
     */
    fun abbeNumber(indexD: Float, indexF: Float, indexC: Float): Float =
        JavaParaxial.abbeNumber(indexD, indexF, indexC)

    /**
     * Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.
     * @param indexShort index at the shorter wavelength. Finite and above 0.
     * @param indexLong index at the longer wavelength. Finite and above 0.
     * @param indexF index at the F line. Finite and above 0.
     * @param indexC index at the C line. Finite and above 0, and not equal to `index_f`.
     * @return The partial dispersion, a number without a unit.
     */
    fun partialDispersion(indexShort: Double, indexLong: Double, indexF: Double, indexC: Double): Double =
        JavaParaxial.partialDispersion(indexShort, indexLong, indexF, indexC)

    /**
     * Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.
     * @param indexShort index at the shorter wavelength. Finite and above 0.
     * @param indexLong index at the longer wavelength. Finite and above 0.
     * @param indexF index at the F line. Finite and above 0.
     * @param indexC index at the C line. Finite and above 0, and not equal to `index_f`.
     * @return The partial dispersion, a number without a unit.
     */
    fun partialDispersion(indexShort: Float, indexLong: Float, indexF: Float, indexC: Float): Float =
        JavaParaxial.partialDispersion(indexShort, indexLong, indexF, indexC)

    /**
     * Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.
     * @param focalLength focal length, in your length unit. Finite and not 0.
     * @param abbe Abbe number of the glass. Finite and not 0.
     * @return The focus shift, in your length unit.
     */
    fun axialColour(focalLength: Double, abbe: Double): Double =
        JavaParaxial.axialColour(focalLength, abbe)

    /**
     * Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.
     * @param focalLength focal length, in your length unit. Finite and not 0.
     * @param abbe Abbe number of the glass. Finite and not 0.
     * @return The focus shift, in your length unit.
     */
    fun axialColour(focalLength: Float, abbe: Float): Float =
        JavaParaxial.axialColour(focalLength, abbe)

    /**
     * Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.
     * @param focalLength focal length of the pair, in your length unit. Finite and not 0.
     * @param partial1 partial dispersion of the first glass. Finite.
     * @param abbe1 Abbe number of the first glass. Finite and not 0.
     * @param partial2 partial dispersion of the second glass. Finite.
     * @param abbe2 Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.
     * @return The focus shift that stays, in your length unit.
     */
    fun secondarySpectrum(focalLength: Double, partial1: Double, abbe1: Double, partial2: Double, abbe2: Double): Double =
        JavaParaxial.secondarySpectrum(focalLength, partial1, abbe1, partial2, abbe2)

    /**
     * Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.
     * @param focalLength focal length of the pair, in your length unit. Finite and not 0.
     * @param partial1 partial dispersion of the first glass. Finite.
     * @param abbe1 Abbe number of the first glass. Finite and not 0.
     * @param partial2 partial dispersion of the second glass. Finite.
     * @param abbe2 Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.
     * @return The focus shift that stays, in your length unit.
     */
    fun secondarySpectrum(focalLength: Float, partial1: Float, abbe1: Float, partial2: Float, abbe2: Float): Float =
        JavaParaxial.secondarySpectrum(focalLength, partial1, abbe1, partial2, abbe2)

    /**
     * Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.
     * @param sums the five Seidel sums for the first stop place. Finite.
     * @param e the stop shift, a number without a unit. Finite.
     * @return The five Seidel sums for the new stop place.
     */
    fun stopShiftSeidel(sums: SeidelSums, e: Double): SeidelSums =
        JavaParaxial.stopShiftSeidel(sums, e)

    /**
     * Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.
     * @param sums the five Seidel sums for the first stop place. Finite.
     * @param e the stop shift, a number without a unit. Finite.
     * @return The five Seidel sums for the new stop place.
     */
    fun stopShiftSeidel(sums: SeidelSumsF32, e: Float): SeidelSumsF32 =
        JavaParaxial.stopShiftSeidel(sums, e)

    /**
     * Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.
     * @param power power of the lens, in 1 per your length unit. Finite and not 0.
     * @param lensIndex index of the glass. Finite and above 1.
     * @param shape the shape factor of the lens. Finite.
     * @param position the object position factor. Finite.
     * @param height marginal ray height at the lens, in your length unit. Finite.
     * @param lagrange the Lagrange invariant of the system. Finite.
     * @return The five Seidel sums for the lens.
     */
    fun thinLensSeidel(power: Double, lensIndex: Double, shape: Double, position: Double, height: Double, lagrange: Double): SeidelSums =
        JavaParaxial.thinLensSeidel(power, lensIndex, shape, position, height, lagrange)

    /**
     * Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.
     * @param power power of the lens, in 1 per your length unit. Finite and not 0.
     * @param lensIndex index of the glass. Finite and above 1.
     * @param shape the shape factor of the lens. Finite.
     * @param position the object position factor. Finite.
     * @param height marginal ray height at the lens, in your length unit. Finite.
     * @param lagrange the Lagrange invariant of the system. Finite.
     * @return The five Seidel sums for the lens.
     */
    fun thinLensSeidel(power: Float, lensIndex: Float, shape: Float, position: Float, height: Float, lagrange: Float): SeidelSumsF32 =
        JavaParaxial.thinLensSeidel(power, lensIndex, shape, position, height, lagrange)

    /**
     * Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.
     * @param lensIndex index of the glass. Finite and above 1.
     * @param position the object position factor. Finite.
     * @return The shape factor of the best lens.
     */
    fun bestFormShape(lensIndex: Double, position: Double): Double =
        JavaParaxial.bestFormShape(lensIndex, position)

    /**
     * Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.
     * @param lensIndex index of the glass. Finite and above 1.
     * @param position the object position factor. Finite.
     * @return The shape factor of the best lens.
     */
    fun bestFormShape(lensIndex: Float, position: Float): Float =
        JavaParaxial.bestFormShape(lensIndex, position)

    /**
     * Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.
     * @param q1 the q parameter of the first beam.
     * @param q2 the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.
     * @return A number from 0 to 1. A value of 1 means a perfect fit.
     */
    fun modeOverlap(q1: Complex, q2: Complex): Double =
        JavaParaxial.modeOverlap(q1, q2)

    /**
     * Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.
     * @param q1 the q parameter of the first beam.
     * @param q2 the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.
     * @return A number from 0 to 1. A value of 1 means a perfect fit.
     */
    fun modeOverlap(q1: ComplexF32, q2: ComplexF32): Float =
        JavaParaxial.modeOverlap(q1, q2)

    /**
     * Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.
     * @param m the system matrix, from the object plane to the image plane. All elements are finite.
     * @param objectDistance distance from the front of the system to the object, in your length unit. Finite.
     * @return An image: its distance and its magnification.
     */
    fun systemImage(m: RayMatrix, objectDistance: Double): Image =
        JavaParaxial.systemImage(m, objectDistance)

    /**
     * Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.
     * @param m the system matrix, from the object plane to the image plane. All elements are finite.
     * @param objectDistance distance from the front of the system to the object, in your length unit. Finite.
     * @return An image: its distance and its magnification.
     */
    fun systemImage(m: RayMatrixF32, objectDistance: Float): ImageF32 =
        JavaParaxial.systemImage(m, objectDistance)

    /**
     * Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.
     * Default values: indexIn = 1.0, indexOut = 1.0.
     * @param power the power of the system, in 1 per your length unit. Finite and not 0.
     * @param frontPrincipalPoint place of the front principal point, in your length unit. Finite.
     * @param backPrincipalPoint place of the back principal point, in the same unit. Finite.
     * @param indexIn index in front. Finite and above 0.
     * @param indexOut index behind. Finite and above 0.
     * @return A ray matrix.
     */
    fun matrixFromCardinal(power: Double, frontPrincipalPoint: Double, backPrincipalPoint: Double, indexIn: Double = 1.0, indexOut: Double = 1.0): RayMatrix =
        JavaParaxial.matrixFromCardinal(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut)

    /**
     * Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.
     * Default values: indexIn = 1.0f, indexOut = 1.0f.
     * @param power the power of the system, in 1 per your length unit. Finite and not 0.
     * @param frontPrincipalPoint place of the front principal point, in your length unit. Finite.
     * @param backPrincipalPoint place of the back principal point, in the same unit. Finite.
     * @param indexIn index in front. Finite and above 0.
     * @param indexOut index behind. Finite and above 0.
     * @return A ray matrix.
     */
    fun matrixFromCardinal(power: Float, frontPrincipalPoint: Float, backPrincipalPoint: Float, indexIn: Float = 1.0f, indexOut: Float = 1.0f): RayMatrixF32 =
        JavaParaxial.matrixFromCardinal(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut)

    /**
     * Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return A number. The cavity is stable when its size is below 1.
     */
    fun roundTripStability(m: RayMatrix): Double =
        JavaParaxial.roundTripStability(m)

    /**
     * Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return A number. The cavity is stable when its size is below 1.
     */
    fun roundTripStability(m: RayMatrixF32): Float =
        JavaParaxial.roundTripStability(m)

    /**
     * Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return The q parameter of the repeating beam, a complex number.
     */
    fun roundTripQ(m: RayMatrix): Complex =
        JavaParaxial.roundTripQ(m)

    /**
     * Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return The q parameter of the repeating beam, a complex number.
     */
    fun roundTripQ(m: RayMatrixF32): ComplexF32 =
        JavaParaxial.roundTripQ(m)

    /**
     * Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return The phase, in radians.
     */
    fun roundTripGouy(m: RayMatrix): Double =
        JavaParaxial.roundTripGouy(m)

    /**
     * Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return The phase, in radians.
     */
    fun roundTripGouy(m: RayMatrixF32): Float =
        JavaParaxial.roundTripGouy(m)

    /**
     * Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.
     * Default values: index = 1.0, m2 = 1.0.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @param m2 the M squared value. Finite and at least 1.
     * @return The Rayleigh range, in your length unit.
     */
    fun rayleighRangeM2(waistRadius: Double, wavelength: Double, index: Double = 1.0, m2: Double = 1.0): Double =
        JavaParaxial.rayleighRangeM2(waistRadius, wavelength, index, m2)

    /**
     * Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.
     * Default values: index = 1.0f, m2 = 1.0f.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @param m2 the M squared value. Finite and at least 1.
     * @return The Rayleigh range, in your length unit.
     */
    fun rayleighRangeM2(waistRadius: Float, wavelength: Float, index: Float = 1.0f, m2: Float = 1.0f): Float =
        JavaParaxial.rayleighRangeM2(waistRadius, wavelength, index, m2)

    /**
     * Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.
     * Default values: index = 1.0, m2 = 1.0.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @param m2 the M squared value. Finite and at least 1.
     * @return The half angle, in radians.
     */
    fun divergenceHalfAngleM2(waistRadius: Double, wavelength: Double, index: Double = 1.0, m2: Double = 1.0): Double =
        JavaParaxial.divergenceHalfAngleM2(waistRadius, wavelength, index, m2)

    /**
     * Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.
     * Default values: index = 1.0f, m2 = 1.0f.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @param m2 the M squared value. Finite and at least 1.
     * @return The half angle, in radians.
     */
    fun divergenceHalfAngleM2(waistRadius: Float, wavelength: Float, index: Float = 1.0f, m2: Float = 1.0f): Float =
        JavaParaxial.divergenceHalfAngleM2(waistRadius, wavelength, index, m2)

    /**
     * Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @param m mode number across, a whole number of 0 or more.
     * @param n mode number up and down, a whole number of 0 or more.
     * @return The phase, in radians.
     */
    fun gouyPhaseHermiteGauss(rayleighRange: Double, z: Double, m: Int, n: Int): Double =
        JavaParaxial.gouyPhaseHermiteGauss(rayleighRange, z, m, n)

    /**
     * Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @param m mode number across, a whole number of 0 or more.
     * @param n mode number up and down, a whole number of 0 or more.
     * @return The phase, in radians.
     */
    fun gouyPhaseHermiteGauss(rayleighRange: Float, z: Float, m: Int, n: Int): Float =
        JavaParaxial.gouyPhaseHermiteGauss(rayleighRange, z, m, n)

    /**
     * Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @param p ring number, a whole number of 0 or more.
     * @param l twist number, any whole number.
     * @return The phase, in radians.
     */
    fun gouyPhaseLaguerreGauss(rayleighRange: Double, z: Double, p: Int, l: Int): Double =
        JavaParaxial.gouyPhaseLaguerreGauss(rayleighRange, z, p, l)

    /**
     * Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @param p ring number, a whole number of 0 or more.
     * @param l twist number, any whole number.
     * @return The phase, in radians.
     */
    fun gouyPhaseLaguerreGauss(rayleighRange: Float, z: Float, p: Int, l: Int): Float =
        JavaParaxial.gouyPhaseLaguerreGauss(rayleighRange, z, p, l)

    /**
     * Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.
     * @param m the matrix of one pass, with finite elements.
     * @param n the number of passes, a whole number of 0 or more.
     * @return A ray matrix.
     */
    fun matrixPower(m: RayMatrix, n: Int): RayMatrix =
        JavaParaxial.matrixPower(m, n)

    /**
     * Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.
     * @param m the matrix of one pass, with finite elements.
     * @param n the number of passes, a whole number of 0 or more.
     * @return A ray matrix.
     */
    fun matrixPower(m: RayMatrixF32, n: Int): RayMatrixF32 =
        JavaParaxial.matrixPower(m, n)

    /**
     * Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @param wavelength wavelength in the cavity, in the same length unit. Finite and above 0.
     * @return Two radii: on the first mirror and on the second mirror.
     */
    fun mirrorSpotRadii(length: Double, curvature1: Double, curvature2: Double, wavelength: Double): MirrorSpotRadii =
        JavaParaxial.mirrorSpotRadii(length, curvature1, curvature2, wavelength)

    /**
     * Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @param wavelength wavelength in the cavity, in the same length unit. Finite and above 0.
     * @return Two radii: on the first mirror and on the second mirror.
     */
    fun mirrorSpotRadii(length: Float, curvature1: Float, curvature2: Float, wavelength: Float): MirrorSpotRadiiF32 =
        JavaParaxial.mirrorSpotRadii(length, curvature1, curvature2, wavelength)

    /**
     * Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.
     * Default values: index = 1.0.
     * @param waistIn radius of the first waist, in your length unit. Above 0.
     * @param waistOut radius of the wanted waist, in the same unit. Above 0.
     * @param focalLength focal length of the lens, in the same unit. Above 0.
     * @param wavelength vacuum wavelength, in the same unit. Above 0.
     * @param index refractive index. Above 0.
     * @return Two distances: from the first waist to the lens, and from the lens to the new waist.
     */
    fun modeMatchingDistances(waistIn: Double, waistOut: Double, focalLength: Double, wavelength: Double, index: Double = 1.0): ModeMatchingDistances =
        JavaParaxial.modeMatchingDistances(waistIn, waistOut, focalLength, wavelength, index)

    /**
     * Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.
     * Default values: index = 1.0f.
     * @param waistIn radius of the first waist, in your length unit. Above 0.
     * @param waistOut radius of the wanted waist, in the same unit. Above 0.
     * @param focalLength focal length of the lens, in the same unit. Above 0.
     * @param wavelength vacuum wavelength, in the same unit. Above 0.
     * @param index refractive index. Above 0.
     * @return Two distances: from the first waist to the lens, and from the lens to the new waist.
     */
    fun modeMatchingDistances(waistIn: Float, waistOut: Float, focalLength: Float, wavelength: Float, index: Float = 1.0f): ModeMatchingDistancesF32 =
        JavaParaxial.modeMatchingDistances(waistIn, waistOut, focalLength, wavelength, index)

    /**
     * Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.
     * @param power the wanted power of the pair, in 1 per your length unit. Finite and not 0.
     * @param abbe1 Abbe number of the first glass. Finite and not 0.
     * @param abbe2 Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.
     * @return Two powers: one for each lens.
     */
    fun achromatPowers(power: Double, abbe1: Double, abbe2: Double): AchromatPowers =
        JavaParaxial.achromatPowers(power, abbe1, abbe2)

    /**
     * Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.
     * @param power the wanted power of the pair, in 1 per your length unit. Finite and not 0.
     * @param abbe1 Abbe number of the first glass. Finite and not 0.
     * @param abbe2 Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.
     * @return Two powers: one for each lens.
     */
    fun achromatPowers(power: Float, abbe1: Float, abbe2: Float): AchromatPowersF32 =
        JavaParaxial.achromatPowers(power, abbe1, abbe2)

    /**
     * Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.
     * @param curvatures a list with the curvature of each surface, in 1 per your length unit. Finite. (an array; its length goes to the C function)
     * @param indices a list with the index after each surface. Above 0. (an array; its length goes to the C function)
     * @param gaps a list with the distance from each surface to the next one, in your length unit. Finite. (an array; its length goes to the C function)
     * @param marginal the marginal ray at the first surface.
     * @param chief the chief ray at the first surface.
     * @return The five Seidel sums for the whole system.
     */
    fun systemSeidel(curvatures: DoubleArray, indices: DoubleArray, gaps: DoubleArray, marginal: Ray, chief: Ray): SeidelSums =
        JavaParaxial.systemSeidel(curvatures, indices, gaps, marginal, chief)

    /**
     * Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.
     * @param curvatures a list with the curvature of each surface, in 1 per your length unit. Finite. (an array; its length goes to the C function)
     * @param indices a list with the index after each surface. Above 0. (an array; its length goes to the C function)
     * @param gaps a list with the distance from each surface to the next one, in your length unit. Finite. (an array; its length goes to the C function)
     * @param marginal the marginal ray at the first surface.
     * @param chief the chief ray at the first surface.
     * @return The five Seidel sums for the whole system.
     */
    fun systemSeidel(curvatures: FloatArray, indices: FloatArray, gaps: FloatArray, marginal: RayF32, chief: RayF32): SeidelSumsF32 =
        JavaParaxial.systemSeidel(curvatures, indices, gaps, marginal, chief)

    /**
     * Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.
     * @param elements a list of matrices in the order that the light meets them. Each element is finite. (an array; its length goes to the C function)
     * @return A ray matrix.
     */
    fun systemMatrix(elements: Array<RayMatrix>): RayMatrix =
        JavaParaxial.systemMatrix(elements)

    /**
     * Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.
     * @param elements a list of matrices in the order that the light meets them. Each element is finite. (an array; its length goes to the C function)
     * @return A ray matrix.
     */
    fun systemMatrix(elements: Array<RayMatrixF32>): RayMatrixF32 =
        JavaParaxial.systemMatrix(elements)

    /**
     * Gives the field of a Hermite-Gauss beam at one point: the real and the imaginary part. Use it to add modes or to compare a mode with a measured beam.
     * Default values: index = 1.0.
     * @param l the order along x (the azimuthal order for Laguerre-Gauss).
     * @param m the order along y.
     * @param x position along x.
     * @param y position along y.
     * @param z position along the axis.
     * @param waistRadius radius of the waist.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The field as a complex number: re is the real part and im is the imaginary part. The total power is 1, so the unit is 1/length.
     */
    fun hermiteGaussAmplitude(l: Int, m: Int, x: Double, y: Double, z: Double, waistRadius: Double, wavelength: Double, index: Double = 1.0): Complex =
        JavaParaxial.hermiteGaussAmplitude(l, m, x, y, z, waistRadius, wavelength, index)

    /**
     * Gives the field of a Hermite-Gauss beam at one point: the real and the imaginary part. Use it to add modes or to compare a mode with a measured beam.
     * Default values: index = 1.0f.
     * @param l the order along x (the azimuthal order for Laguerre-Gauss).
     * @param m the order along y.
     * @param x position along x.
     * @param y position along y.
     * @param z position along the axis.
     * @param waistRadius radius of the waist.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The field as a complex number: re is the real part and im is the imaginary part. The total power is 1, so the unit is 1/length.
     */
    fun hermiteGaussAmplitude(l: Int, m: Int, x: Float, y: Float, z: Float, waistRadius: Float, wavelength: Float, index: Float = 1.0f): ComplexF32 =
        JavaParaxial.hermiteGaussAmplitude(l, m, x, y, z, waistRadius, wavelength, index)

    /**
     * Gives the intensity of a Hermite-Gauss beam at one point. Use it to plot the pattern of a mode.
     * Default values: index = 1.0.
     * @param l the order along x (the azimuthal order for Laguerre-Gauss).
     * @param m the order along y.
     * @param x position along x.
     * @param y position along y.
     * @param z position along the axis.
     * @param waistRadius radius of the waist.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The intensity, in 1/length squared.
     */
    fun hermiteGaussIntensity(l: Int, m: Int, x: Double, y: Double, z: Double, waistRadius: Double, wavelength: Double, index: Double = 1.0): Double =
        JavaParaxial.hermiteGaussIntensity(l, m, x, y, z, waistRadius, wavelength, index)

    /**
     * Gives the intensity of a Hermite-Gauss beam at one point. Use it to plot the pattern of a mode.
     * Default values: index = 1.0f.
     * @param l the order along x (the azimuthal order for Laguerre-Gauss).
     * @param m the order along y.
     * @param x position along x.
     * @param y position along y.
     * @param z position along the axis.
     * @param waistRadius radius of the waist.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The intensity, in 1/length squared.
     */
    fun hermiteGaussIntensity(l: Int, m: Int, x: Float, y: Float, z: Float, waistRadius: Float, wavelength: Float, index: Float = 1.0f): Float =
        JavaParaxial.hermiteGaussIntensity(l, m, x, y, z, waistRadius, wavelength, index)

    /**
     * Gives the field of a Laguerre-Gauss beam at one point: the real and the imaginary part. Use it for beams with a ring pattern or a twisting phase.
     * Default values: index = 1.0.
     * @param p the radial order.
     * @param l the order along x (the azimuthal order for Laguerre-Gauss).
     * @param r distance from the axis.
     * @param phi angle around the axis.
     * @param z position along the axis.
     * @param waistRadius radius of the waist.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The field as a complex number: re is the real part and im is the imaginary part. The total power is 1, so the unit is 1/length.
     */
    fun laguerreGaussAmplitude(p: Int, l: Int, r: Double, phi: Double, z: Double, waistRadius: Double, wavelength: Double, index: Double = 1.0): Complex =
        JavaParaxial.laguerreGaussAmplitude(p, l, r, phi, z, waistRadius, wavelength, index)

    /**
     * Gives the field of a Laguerre-Gauss beam at one point: the real and the imaginary part. Use it for beams with a ring pattern or a twisting phase.
     * Default values: index = 1.0f.
     * @param p the radial order.
     * @param l the order along x (the azimuthal order for Laguerre-Gauss).
     * @param r distance from the axis.
     * @param phi angle around the axis.
     * @param z position along the axis.
     * @param waistRadius radius of the waist.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The field as a complex number: re is the real part and im is the imaginary part. The total power is 1, so the unit is 1/length.
     */
    fun laguerreGaussAmplitude(p: Int, l: Int, r: Float, phi: Float, z: Float, waistRadius: Float, wavelength: Float, index: Float = 1.0f): ComplexF32 =
        JavaParaxial.laguerreGaussAmplitude(p, l, r, phi, z, waistRadius, wavelength, index)

    /**
     * Gives the intensity of a Laguerre-Gauss beam at one point. Use it to plot the rings of a mode.
     * Default values: index = 1.0.
     * @param p the radial order.
     * @param l the order along x (the azimuthal order for Laguerre-Gauss).
     * @param r distance from the axis.
     * @param phi angle around the axis.
     * @param z position along the axis.
     * @param waistRadius radius of the waist.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The intensity, in 1/length squared.
     */
    fun laguerreGaussIntensity(p: Int, l: Int, r: Double, phi: Double, z: Double, waistRadius: Double, wavelength: Double, index: Double = 1.0): Double =
        JavaParaxial.laguerreGaussIntensity(p, l, r, phi, z, waistRadius, wavelength, index)

    /**
     * Gives the intensity of a Laguerre-Gauss beam at one point. Use it to plot the rings of a mode.
     * Default values: index = 1.0f.
     * @param p the radial order.
     * @param l the order along x (the azimuthal order for Laguerre-Gauss).
     * @param r distance from the axis.
     * @param phi angle around the axis.
     * @param z position along the axis.
     * @param waistRadius radius of the waist.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The intensity, in 1/length squared.
     */
    fun laguerreGaussIntensity(p: Int, l: Int, r: Float, phi: Float, z: Float, waistRadius: Float, wavelength: Float, index: Float = 1.0f): Float =
        JavaParaxial.laguerreGaussIntensity(p, l, r, phi, z, waistRadius, wavelength, index)

    /**
     * Gives the field of an elliptical Gaussian beam at one point: the real and the imaginary part. Use it when the two axes have different waists or waist positions.
     * Default values: index = 1.0.
     * @param x position along x.
     * @param y position along y.
     * @param z position along the axis.
     * @param waistX waist radius along x.
     * @param waistY waist radius along y.
     * @param z0X position of the waist along x.
     * @param z0Y position of the waist along y.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The field as a complex number: re is the real part and im is the imaginary part. The total power is 1, so the unit is 1/length.
     */
    fun ellipticalGaussAmplitude(x: Double, y: Double, z: Double, waistX: Double, waistY: Double, z0X: Double, z0Y: Double, wavelength: Double, index: Double = 1.0): Complex =
        JavaParaxial.ellipticalGaussAmplitude(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index)

    /**
     * Gives the field of an elliptical Gaussian beam at one point: the real and the imaginary part. Use it when the two axes have different waists or waist positions.
     * Default values: index = 1.0f.
     * @param x position along x.
     * @param y position along y.
     * @param z position along the axis.
     * @param waistX waist radius along x.
     * @param waistY waist radius along y.
     * @param z0X position of the waist along x.
     * @param z0Y position of the waist along y.
     * @param wavelength vacuum wavelength.
     * @param index refractive index.
     * @return The field as a complex number: re is the real part and im is the imaginary part. The total power is 1, so the unit is 1/length.
     */
    fun ellipticalGaussAmplitude(x: Float, y: Float, z: Float, waistX: Float, waistY: Float, z0X: Float, z0Y: Float, wavelength: Float, index: Float = 1.0f): ComplexF32 =
        JavaParaxial.ellipticalGaussAmplitude(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index)

    /**
     * Calls propagation with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param distance the input distance
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun propagation(distance: Measured): Propagated =
        JavaParaxial.propagation(distance)

    /**
     * Calls thinLens with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param focalLength the input focal_length
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thinLens(focalLength: Measured): Propagated =
        JavaParaxial.thinLens(focalLength)

    /**
     * Calls curvedMirror with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param curvature the input curvature
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun curvedMirror(curvature: Measured): Propagated =
        JavaParaxial.curvedMirror(curvature)

    /**
     * Calls curvedInterface with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param curvature the input curvature
     * @param indexBefore the input index_before
     * @param indexAfter the input index_after
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun curvedInterface(curvature: Measured, indexBefore: Measured, indexAfter: Measured): Propagated =
        JavaParaxial.curvedInterface(curvature, indexBefore, indexAfter)

    /**
     * Calls grinMedium with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param length the input length
     * @param gradient the input gradient
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun grinMedium(length: Measured, gradient: Measured): Propagated =
        JavaParaxial.grinMedium(length, gradient)

    /**
     * Calls realTransfer with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param distance the input distance
     * @param rayHeight the input ray.height
     * @param raySlope the input ray.slope
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun realTransfer(distance: Measured, rayHeight: Measured, raySlope: Measured): Propagated =
        JavaParaxial.realTransfer(distance, rayHeight, raySlope)

    /**
     * Calls realRefract with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param curvature the input curvature
     * @param indexBefore the input index_before
     * @param indexAfter the input index_after
     * @param rayHeight the input ray.height
     * @param raySlope the input ray.slope
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun realRefract(curvature: Measured, indexBefore: Measured, indexAfter: Measured, rayHeight: Measured, raySlope: Measured): Propagated =
        JavaParaxial.realRefract(curvature, indexBefore, indexAfter, rayHeight, raySlope)

    /**
     * Calls rayleighRange with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: index = Measured.exact(1.0).
     * @param waistRadius the input waist_radius
     * @param wavelength the input wavelength
     * @param index the input index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun rayleighRange(waistRadius: Measured, wavelength: Measured, index: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.rayleighRange(waistRadius, wavelength, index)

    /**
     * Calls beamRadius with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param waistRadius the input waist_radius
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun beamRadius(waistRadius: Measured, rayleighRange: Measured, z: Measured): Propagated =
        JavaParaxial.beamRadius(waistRadius, rayleighRange, z)

    /**
     * Calls wavefrontCurvature with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun wavefrontCurvature(rayleighRange: Measured, z: Measured): Propagated =
        JavaParaxial.wavefrontCurvature(rayleighRange, z)

    /**
     * Calls gouyPhase with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gouyPhase(rayleighRange: Measured, z: Measured): Propagated =
        JavaParaxial.gouyPhase(rayleighRange, z)

    /**
     * Calls divergenceHalfAngle with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: index = Measured.exact(1.0).
     * @param waistRadius the input waist_radius
     * @param wavelength the input wavelength
     * @param index the input index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun divergenceHalfAngle(waistRadius: Measured, wavelength: Measured, index: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.divergenceHalfAngle(waistRadius, wavelength, index)

    /**
     * Calls waistFromBeam with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: index = Measured.exact(1.0).
     * @param beamRadius the input beam_radius
     * @param curvature the input curvature
     * @param wavelength the input wavelength
     * @param index the input index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun waistFromBeam(beamRadius: Measured, curvature: Measured, wavelength: Measured, index: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.waistFromBeam(beamRadius, curvature, wavelength, index)

    /**
     * Calls rayleighRangeM2 with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: index = Measured.exact(1.0), m2 = Measured.exact(1.0).
     * @param waistRadius the input waist_radius
     * @param wavelength the input wavelength
     * @param index the input index
     * @param m2 the input m2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun rayleighRangeM2(waistRadius: Measured, wavelength: Measured, index: Measured = Measured.exact(1.0), m2: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.rayleighRangeM2(waistRadius, wavelength, index, m2)

    /**
     * Calls divergenceHalfAngleM2 with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: index = Measured.exact(1.0), m2 = Measured.exact(1.0).
     * @param waistRadius the input waist_radius
     * @param wavelength the input wavelength
     * @param index the input index
     * @param m2 the input m2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun divergenceHalfAngleM2(waistRadius: Measured, wavelength: Measured, index: Measured = Measured.exact(1.0), m2: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.divergenceHalfAngleM2(waistRadius, wavelength, index, m2)

    /**
     * Calls gouyPhaseHermiteGauss with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @param m an exact integer input
     * @param n an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gouyPhaseHermiteGauss(rayleighRange: Measured, z: Measured, m: Int, n: Int): Propagated =
        JavaParaxial.gouyPhaseHermiteGauss(rayleighRange, z, m, n)

    /**
     * Calls gouyPhaseLaguerreGauss with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @param p an exact integer input
     * @param l an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gouyPhaseLaguerreGauss(rayleighRange: Measured, z: Measured, p: Int, l: Int): Propagated =
        JavaParaxial.gouyPhaseLaguerreGauss(rayleighRange, z, p, l)

    /**
     * Calls waistAfterSystem with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: indexIn = Measured.exact(1.0), indexOut = Measured.exact(1.0).
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param waistRadius the input waist.radius
     * @param waistPosition the input waist.position
     * @param wavelength the input wavelength
     * @param indexIn the input index_in
     * @param indexOut the input index_out
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun waistAfterSystem(mA: Measured, mB: Measured, mC: Measured, mD: Measured, waistRadius: Measured, waistPosition: Measured, wavelength: Measured, indexIn: Measured = Measured.exact(1.0), indexOut: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.waistAfterSystem(mA, mB, mC, mD, waistRadius, waistPosition, wavelength, indexIn, indexOut)

    /**
     * Calls modeMatchingDistances with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: index = Measured.exact(1.0).
     * @param waistIn the input waist_in
     * @param waistOut the input waist_out
     * @param focalLength the input focal_length
     * @param wavelength the input wavelength
     * @param index the input index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun modeMatchingDistances(waistIn: Measured, waistOut: Measured, focalLength: Measured, wavelength: Measured, index: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.modeMatchingDistances(waistIn, waistOut, focalLength, wavelength, index)

    /**
     * Calls systemImage with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param objectDistance the input object_distance
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun systemImage(mA: Measured, mB: Measured, mC: Measured, mD: Measured, objectDistance: Measured): Propagated =
        JavaParaxial.systemImage(mA, mB, mC, mD, objectDistance)

    /**
     * Calls cardinalPoints with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: indexIn = Measured.exact(1.0), indexOut = Measured.exact(1.0).
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param indexIn the input index_in
     * @param indexOut the input index_out
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun cardinalPoints(mA: Measured, mB: Measured, mC: Measured, mD: Measured, indexIn: Measured = Measured.exact(1.0), indexOut: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.cardinalPoints(mA, mB, mC, mD, indexIn, indexOut)

    /**
     * Calls matrixFromCardinal with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: indexIn = Measured.exact(1.0), indexOut = Measured.exact(1.0).
     * @param power the input power
     * @param frontPrincipalPoint the input front_principal_point
     * @param backPrincipalPoint the input back_principal_point
     * @param indexIn the input index_in
     * @param indexOut the input index_out
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun matrixFromCardinal(power: Measured, frontPrincipalPoint: Measured, backPrincipalPoint: Measured, indexIn: Measured = Measured.exact(1.0), indexOut: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.matrixFromCardinal(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut)

    /**
     * Calls gParameter with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param length the input length
     * @param curvature the input curvature
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gParameter(length: Measured, curvature: Measured): Propagated =
        JavaParaxial.gParameter(length, curvature)

    /**
     * Calls gouyPhaseOnePass with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param length the input length
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun gouyPhaseOnePass(length: Measured, curvature1: Measured, curvature2: Measured): Propagated =
        JavaParaxial.gouyPhaseOnePass(length, curvature1, curvature2)

    /**
     * Calls cavityWaist with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param length the input length
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @param wavelength the input wavelength
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun cavityWaist(length: Measured, curvature1: Measured, curvature2: Measured, wavelength: Measured): Propagated =
        JavaParaxial.cavityWaist(length, curvature1, curvature2, wavelength)

    /**
     * Calls mirrorSpotRadii with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param length the input length
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @param wavelength the input wavelength
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun mirrorSpotRadii(length: Measured, curvature1: Measured, curvature2: Measured, wavelength: Measured): Propagated =
        JavaParaxial.mirrorSpotRadii(length, curvature1, curvature2, wavelength)

    /**
     * Calls thickLensMatrix with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: mediumIndex = Measured.exact(1.0).
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @param thickness the input thickness
     * @param lensIndex the input lens_index
     * @param mediumIndex the input medium_index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thickLensMatrix(curvature1: Measured, curvature2: Measured, thickness: Measured, lensIndex: Measured, mediumIndex: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.thickLensMatrix(curvature1, curvature2, thickness, lensIndex, mediumIndex)

    /**
     * Calls thickLensFocalLength with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * Default values: mediumIndex = Measured.exact(1.0).
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @param thickness the input thickness
     * @param lensIndex the input lens_index
     * @param mediumIndex the input medium_index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thickLensFocalLength(curvature1: Measured, curvature2: Measured, thickness: Measured, lensIndex: Measured, mediumIndex: Measured = Measured.exact(1.0)): Propagated =
        JavaParaxial.thickLensFocalLength(curvature1, curvature2, thickness, lensIndex, mediumIndex)

    /**
     * Calls thinLensImage with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param focalLength the input focal_length
     * @param objectDistance the input object_distance
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thinLensImage(focalLength: Measured, objectDistance: Measured): Propagated =
        JavaParaxial.thinLensImage(focalLength, objectDistance)

    /**
     * Calls abbeNumber with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param indexD the input index_d
     * @param indexF the input index_f
     * @param indexC the input index_c
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun abbeNumber(indexD: Measured, indexF: Measured, indexC: Measured): Propagated =
        JavaParaxial.abbeNumber(indexD, indexF, indexC)

    /**
     * Calls partialDispersion with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param indexShort the input index_short
     * @param indexLong the input index_long
     * @param indexF the input index_f
     * @param indexC the input index_c
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun partialDispersion(indexShort: Measured, indexLong: Measured, indexF: Measured, indexC: Measured): Propagated =
        JavaParaxial.partialDispersion(indexShort, indexLong, indexF, indexC)

    /**
     * Calls axialColour with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param focalLength the input focal_length
     * @param abbe the input abbe
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun axialColour(focalLength: Measured, abbe: Measured): Propagated =
        JavaParaxial.axialColour(focalLength, abbe)

    /**
     * Calls achromatPowers with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param power the input power
     * @param abbe1 the input abbe_1
     * @param abbe2 the input abbe_2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun achromatPowers(power: Measured, abbe1: Measured, abbe2: Measured): Propagated =
        JavaParaxial.achromatPowers(power, abbe1, abbe2)

    /**
     * Calls secondarySpectrum with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param focalLength the input focal_length
     * @param partial1 the input partial_1
     * @param abbe1 the input abbe_1
     * @param partial2 the input partial_2
     * @param abbe2 the input abbe_2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun secondarySpectrum(focalLength: Measured, partial1: Measured, abbe1: Measured, partial2: Measured, abbe2: Measured): Propagated =
        JavaParaxial.secondarySpectrum(focalLength, partial1, abbe1, partial2, abbe2)

    /**
     * Calls surfaceSeidel with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param curvature the input curvature
     * @param indexBefore the input index_before
     * @param indexAfter the input index_after
     * @param marginalHeight the input marginal.height
     * @param marginalSlope the input marginal.slope
     * @param chiefHeight the input chief.height
     * @param chiefSlope the input chief.slope
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun surfaceSeidel(curvature: Measured, indexBefore: Measured, indexAfter: Measured, marginalHeight: Measured, marginalSlope: Measured, chiefHeight: Measured, chiefSlope: Measured): Propagated =
        JavaParaxial.surfaceSeidel(curvature, indexBefore, indexAfter, marginalHeight, marginalSlope, chiefHeight, chiefSlope)

    /**
     * Calls stopShiftSeidel with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param sumsSpherical the input sums.spherical
     * @param sumsComa the input sums.coma
     * @param sumsAstigmatism the input sums.astigmatism
     * @param sumsPetzval the input sums.petzval
     * @param sumsDistortion the input sums.distortion
     * @param e the input e
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun stopShiftSeidel(sumsSpherical: Measured, sumsComa: Measured, sumsAstigmatism: Measured, sumsPetzval: Measured, sumsDistortion: Measured, e: Measured): Propagated =
        JavaParaxial.stopShiftSeidel(sumsSpherical, sumsComa, sumsAstigmatism, sumsPetzval, sumsDistortion, e)

    /**
     * Calls thinLensSeidel with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param power the input power
     * @param lensIndex the input lens_index
     * @param shape the input shape
     * @param position the input position
     * @param height the input height
     * @param lagrange the input lagrange
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun thinLensSeidel(power: Measured, lensIndex: Measured, shape: Measured, position: Measured, height: Measured, lagrange: Measured): Propagated =
        JavaParaxial.thinLensSeidel(power, lensIndex, shape, position, height, lagrange)

    /**
     * Calls bestFormShape with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param lensIndex the input lens_index
     * @param position the input position
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun bestFormShape(lensIndex: Measured, position: Measured): Propagated =
        JavaParaxial.bestFormShape(lensIndex, position)

    /**
     * Calls compose with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param secondA the input second.a
     * @param secondB the input second.b
     * @param secondC the input second.c
     * @param secondD the input second.d
     * @param firstA the input first.a
     * @param firstB the input first.b
     * @param firstC the input first.c
     * @param firstD the input first.d
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun compose(secondA: Measured, secondB: Measured, secondC: Measured, secondD: Measured, firstA: Measured, firstB: Measured, firstC: Measured, firstD: Measured): Propagated =
        JavaParaxial.compose(secondA, secondB, secondC, secondD, firstA, firstB, firstC, firstD)

    /**
     * Calls traceRay with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param rayHeight the input ray.height
     * @param raySlope the input ray.slope
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun traceRay(mA: Measured, mB: Measured, mC: Measured, mD: Measured, rayHeight: Measured, raySlope: Measured): Propagated =
        JavaParaxial.traceRay(mA, mB, mC, mD, rayHeight, raySlope)

    /**
     * Calls determinant with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun determinant(mA: Measured, mB: Measured, mC: Measured, mD: Measured): Propagated =
        JavaParaxial.determinant(mA, mB, mC, mD)

    /**
     * Calls matrixPower with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param n an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun matrixPower(mA: Measured, mB: Measured, mC: Measured, mD: Measured, n: Int): Propagated =
        JavaParaxial.matrixPower(mA, mB, mC, mD, n)

    /**
     * Calls transformQ with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param qRe the input q.re
     * @param qIm the input q.im
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun transformQ(mA: Measured, mB: Measured, mC: Measured, mD: Measured, qRe: Measured, qIm: Measured): Propagated =
        JavaParaxial.transformQ(mA, mB, mC, mD, qRe, qIm)

    /**
     * Calls modeOverlap with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param q1Re the input q1.re
     * @param q1Im the input q1.im
     * @param q2Re the input q2.re
     * @param q2Im the input q2.im
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun modeOverlap(q1Re: Measured, q1Im: Measured, q2Re: Measured, q2Im: Measured): Propagated =
        JavaParaxial.modeOverlap(q1Re, q1Im, q2Re, q2Im)

    /**
     * Calls roundTripQ with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun roundTripQ(mA: Measured, mB: Measured, mC: Measured, mD: Measured): Propagated =
        JavaParaxial.roundTripQ(mA, mB, mC, mD)

    /**
     * Calls roundTripGouy with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun roundTripGouy(mA: Measured, mB: Measured, mC: Measured, mD: Measured): Propagated =
        JavaParaxial.roundTripGouy(mA, mB, mC, mD)

    /**
     * Calls roundTripStability with numbers that have an uncertainty, in the order of the plain method.
     * Use [Measured#exact(double)] for an exact input.
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    fun roundTripStability(mA: Measured, mB: Measured, mC: Measured, mD: Measured): Propagated =
        JavaParaxial.roundTripStability(mA, mB, mC, mD)
}
