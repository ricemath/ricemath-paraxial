package com.ricemath.paraxial;
import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
/**
 * Java binding of the C library of ricemath-paraxial, through the Foreign Function and Memory API.
 * Each method calls one function of the C library. A method with {@code double} arguments is the f64 form.
 * A method with {@code float} arguments, or with a record whose name ends in {@code F32}, is the f32 form.
 * Give a {@code double} literal such as {@code 1.0}: an {@code int} literal selects the f32 form.
 * A result is a {@code double}, a {@code float} or a record. A rejected input throws {@link ParaxialException}.
 * Every method is safe to call from more than one thread.
 */
public final class Paraxial {
    private Paraxial() {
    }
    /**
     * Result of achromatPowers.
     * @param power1 The value power 1.
     * @param power2 The value power 2.
     */
    public record AchromatPowers(double power1, double power2) {
    }
    /**
     * Result of achromatPowers.
     * @param power1 The value power 1.
     * @param power2 The value power 2.
     */
    public record AchromatPowersF32(float power1, float power2) {
    }
    /**
     * C cardinal points, positive along light travel from the input or output plane.
     * @param power Power (inverse length).
     * @param frontFocalPoint Front focal point from the input plane (length).
     * @param backFocalPoint Back focal point from the output plane (length).
     * @param frontPrincipalPoint Front principal point from the input plane (length).
     * @param backPrincipalPoint Back principal point from the output plane (length).
     * @param frontNodalPoint Front nodal point from the input plane (length).
     * @param backNodalPoint Back nodal point from the output plane (length).
     */
    public record CardinalPoints(double power, double frontFocalPoint, double backFocalPoint, double frontPrincipalPoint, double backPrincipalPoint, double frontNodalPoint, double backNodalPoint) {
    }
    /**
     * C cardinal points, positive along light travel from the input or output plane.
     * @param power Power (inverse length).
     * @param frontFocalPoint Front focal point from the input plane (length).
     * @param backFocalPoint Back focal point from the output plane (length).
     * @param frontPrincipalPoint Front principal point from the input plane (length).
     * @param backPrincipalPoint Back principal point from the output plane (length).
     * @param frontNodalPoint Front nodal point from the input plane (length).
     * @param backNodalPoint Back nodal point from the output plane (length).
     */
    public record CardinalPointsF32(float power, float frontFocalPoint, float backFocalPoint, float frontPrincipalPoint, float backPrincipalPoint, float frontNodalPoint, float backNodalPoint) {
    }
    /**
     * C complex number.
     * @param re Real component.
     * @param im Imaginary component.
     */
    public record Complex(double re, double im) {
    }
    /**
     * C complex number.
     * @param re Real component.
     * @param im Imaginary component.
     */
    public record ComplexF32(float re, float im) {
    }
    /**
     * C lens image.
     * @param distance Image distance (length), negative for a virtual image.
     * @param magnification Transverse magnification (dimensionless).
     */
    public record Image(double distance, double magnification) {
    }
    /**
     * C lens image.
     * @param distance Image distance (length), negative for a virtual image.
     * @param magnification Transverse magnification (dimensionless).
     */
    public record ImageF32(float distance, float magnification) {
    }
    /**
     * Result of mirrorSpotRadii.
     * @param mirror1 The value mirror 1.
     * @param mirror2 The value mirror 2.
     */
    public record MirrorSpotRadii(double mirror1, double mirror2) {
    }
    /**
     * Result of mirrorSpotRadii.
     * @param mirror1 The value mirror 1.
     * @param mirror2 The value mirror 2.
     */
    public record MirrorSpotRadiiF32(float mirror1, float mirror2) {
    }
    /**
     * Result of modeMatchingDistances.
     * @param distanceIn The value distance in.
     * @param distanceOut The value distance out.
     */
    public record ModeMatchingDistances(double distanceIn, double distanceOut) {
    }
    /**
     * Result of modeMatchingDistances.
     * @param distanceIn The value distance in.
     * @param distanceOut The value distance out.
     */
    public record ModeMatchingDistancesF32(float distanceIn, float distanceOut) {
    }
    /**
     * C paraxial ray.
     * @param height Height (length).
     * @param slope Slope in the medium (dimensionless).
     */
    public record Ray(double height, double slope) {
    }
    /**
     * C paraxial ray.
     * @param height Height (length).
     * @param slope Slope in the medium (dimensionless).
     */
    public record RayF32(float height, float slope) {
    }
    /**
     * C ray transfer matrix.
     * @param a Height per height.
     * @param b Height per slope (length).
     * @param c Slope per height (inverse length).
     * @param d Slope per slope.
     */
    public record RayMatrix(double a, double b, double c, double d) {
    }
    /**
     * C ray transfer matrix.
     * @param a Height per height.
     * @param b Height per slope (length).
     * @param c Slope per height (inverse length).
     * @param d Slope per slope.
     */
    public record RayMatrixF32(float a, float b, float c, float d) {
    }
    /**
     * C surface Seidel sums, each in length units.
     * @param spherical Spherical aberration.
     * @param coma Coma.
     * @param astigmatism Astigmatism.
     * @param petzval Petzval curvature of field.
     * @param distortion Distortion.
     */
    public record SeidelSums(double spherical, double coma, double astigmatism, double petzval, double distortion) {
    }
    /**
     * C surface Seidel sums, each in length units.
     * @param spherical Spherical aberration.
     * @param coma Coma.
     * @param astigmatism Astigmatism.
     * @param petzval Petzval curvature of field.
     * @param distortion Distortion.
     */
    public record SeidelSumsF32(float spherical, float coma, float astigmatism, float petzval, float distortion) {
    }
    /**
     * C beam waist.
     * @param radius Waist radius (length).
     * @param position Signed position relative to the reference plane (length).
     */
    public record Waist(double radius, double position) {
    }
    /**
     * C beam waist.
     * @param radius Waist radius (length).
     * @param position Signed position relative to the reference plane (length).
     */
    public record WaistF32(float radius, float position) {
    }
    /**
     * Gives the version of the C library.
     * @return the version text
     */
    public static String version() {
        return Native.version();
    }
    /**
     * Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.
     * @param distance length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.
     * @return A ray matrix.
     */
    public static RayMatrix propagation(double distance) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_propagation", distance, out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.
     * @param distance length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.
     * @return A ray matrix.
     */
    public static RayMatrixF32 propagation(float distance) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_propagation_f32", distance, out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.
     * @param focalLength focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.
     * @return A ray matrix.
     */
    public static RayMatrix thinLens(double focalLength) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_thin_lens", focalLength, out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.
     * @param focalLength focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.
     * @return A ray matrix.
     */
    public static RayMatrixF32 thinLens(float focalLength) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_thin_lens_f32", focalLength, out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.
     * @param curvature one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.
     * @return A ray matrix.
     */
    public static RayMatrix curvedMirror(double curvature) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_curved_mirror", curvature, out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.
     * @param curvature one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.
     * @return A ray matrix.
     */
    public static RayMatrixF32 curvedMirror(float curvature) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_curved_mirror_f32", curvature, out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Gives the matrix for one curved surface between two materials. Use it for one face of a lens.
     * @param curvature one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat.
     * @param indexBefore refractive index in front of the surface, above 0.
     * @param indexAfter refractive index behind the surface, above 0.
     * @return A ray matrix.
     */
    public static RayMatrix curvedInterface(double curvature, double indexBefore, double indexAfter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_curved_interface", curvature, indexBefore, indexAfter, out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Gives the matrix for one curved surface between two materials. Use it for one face of a lens.
     * @param curvature one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat.
     * @param indexBefore refractive index in front of the surface, above 0.
     * @param indexAfter refractive index behind the surface, above 0.
     * @return A ray matrix.
     */
    public static RayMatrixF32 curvedInterface(float curvature, float indexBefore, float indexAfter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_curved_interface_f32", curvature, indexBefore, indexAfter, out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.
     * @param second the matrix of the part that light meets second.
     * @param first the matrix of the part that light meets first. All elements are finite.
     * @return A ray matrix.
     */
    public static RayMatrix compose(RayMatrix second, RayMatrix first) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_compose", Codec.pack(arena, second), Codec.pack(arena, first), out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.
     * @param second the matrix of the part that light meets second.
     * @param first the matrix of the part that light meets first. All elements are finite.
     * @return A ray matrix.
     */
    public static RayMatrixF32 compose(RayMatrixF32 second, RayMatrixF32 first) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_compose_f32", Codec.pack(arena, second), Codec.pack(arena, first), out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Follows one ray through a system. Use it to find the height and slope of a ray after the system.
     * @param m the system matrix, with finite elements.
     * @param ray the start height, in your length unit, and the start slope, in radians. Both are finite.
     * @return A ray with the new height and slope.
     */
    public static Ray traceRay(RayMatrix m, Ray ray) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_trace_ray", Codec.pack(arena, m), Codec.pack(arena, ray), out);
            return Codec.unpack(out, Ray.class);
        }
    }
    /**
     * Follows one ray through a system. Use it to find the height and slope of a ray after the system.
     * @param m the system matrix, with finite elements.
     * @param ray the start height, in your length unit, and the start slope, in radians. Both are finite.
     * @return A ray with the new height and slope.
     */
    public static RayF32 traceRay(RayMatrixF32 m, RayF32 ray) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_trace_ray_f32", Codec.pack(arena, m), Codec.pack(arena, ray), out);
            return Codec.unpack(out, RayF32.class);
        }
    }
    /**
     * Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.
     * @param m a matrix with finite elements.
     * @return One number.
     */
    public static double determinant(RayMatrix m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_determinant", Codec.pack(arena, m), out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.
     * @param m a matrix with finite elements.
     * @return One number.
     */
    public static float determinant(RayMatrixF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_determinant_f32", Codec.pack(arena, m), out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index of the medium. Finite and above 0.
     * @return The Rayleigh range, in your length unit.
     */
    public static double rayleighRange(double waistRadius, double wavelength, double index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_rayleigh_range", waistRadius, wavelength, index, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index of the medium. Finite and above 0.
     * @return The Rayleigh range, in your length unit.
     */
    public static float rayleighRange(float waistRadius, float wavelength, float index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_rayleigh_range_f32", waistRadius, wavelength, index, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.
     * @param waistRadius radius at the waist, in your length unit. Finite and above 0.
     * @param rayleighRange the Rayleigh range, in the same unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite. Positive is after the waist.
     * @return The beam radius at `z`, in your length unit.
     */
    public static double beamRadius(double waistRadius, double rayleighRange, double z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_beam_radius", waistRadius, rayleighRange, z, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.
     * @param waistRadius radius at the waist, in your length unit. Finite and above 0.
     * @param rayleighRange the Rayleigh range, in the same unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite. Positive is after the waist.
     * @return The beam radius at `z`, in your length unit.
     */
    public static float beamRadius(float waistRadius, float rayleighRange, float z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_beam_radius_f32", waistRadius, rayleighRange, z, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @return The curvature, in 1 per your length unit. It is 0 at the waist.
     */
    public static double wavefrontCurvature(double rayleighRange, double z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_wavefront_curvature", rayleighRange, z, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @return The curvature, in 1 per your length unit. It is 0 at the waist.
     */
    public static float wavefrontCurvature(float rayleighRange, float z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_wavefront_curvature_f32", rayleighRange, z, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @return The phase, in radians.
     */
    public static double gouyPhase(double rayleighRange, double z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_gouy_phase", rayleighRange, z, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @return The phase, in radians.
     */
    public static float gouyPhase(float rayleighRange, float z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_gouy_phase_f32", rayleighRange, z, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @return The half angle, in radians.
     */
    public static double divergenceHalfAngle(double waistRadius, double wavelength, double index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_divergence_half_angle", waistRadius, wavelength, index, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @return The half angle, in radians.
     */
    public static float divergenceHalfAngle(float waistRadius, float wavelength, float index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_divergence_half_angle_f32", waistRadius, wavelength, index, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.
     * @param beamRadius radius at the measured place, in your length unit. Finite and above 0.
     * @param curvature wave front curvature there, in 1 per your length unit. Finite.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @return A waist: its radius and its distance from the measured place.
     */
    public static Waist waistFromBeam(double beamRadius, double curvature, double wavelength, double index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_waist_from_beam", beamRadius, curvature, wavelength, index, out);
            return Codec.unpack(out, Waist.class);
        }
    }
    /**
     * Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.
     * @param beamRadius radius at the measured place, in your length unit. Finite and above 0.
     * @param curvature wave front curvature there, in 1 per your length unit. Finite.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @return A waist: its radius and its distance from the measured place.
     */
    public static WaistF32 waistFromBeam(float beamRadius, float curvature, float wavelength, float index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_waist_from_beam_f32", beamRadius, curvature, wavelength, index, out);
            return Codec.unpack(out, WaistF32.class);
        }
    }
    /**
     * Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.
     * @param m the system matrix. All elements are finite.
     * @param q the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.
     * @return The q parameter after the system.
     */
    public static Complex transformQ(RayMatrix m, Complex q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_transform_q", Codec.pack(arena, m), Codec.pack(arena, q), out);
            return Codec.unpack(out, Complex.class);
        }
    }
    /**
     * Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.
     * @param m the system matrix. All elements are finite.
     * @param q the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.
     * @return The q parameter after the system.
     */
    public static ComplexF32 transformQ(RayMatrixF32 m, ComplexF32 q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_transform_q_f32", Codec.pack(arena, m), Codec.pack(arena, q), out);
            return Codec.unpack(out, ComplexF32.class);
        }
    }
    /**
     * Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.
     * @param m the system matrix. All elements are finite.
     * @param waist the waist before the system: its radius and its position.
     * @param wavelength vacuum wavelength, in your length unit. Finite and above 0.
     * @param indexIn index before the system, above 0.
     * @param indexOut index after the system, above 0.
     * @return The new waist: its radius and its position.
     */
    public static Waist waistAfterSystem(RayMatrix m, Waist waist, double wavelength, double indexIn, double indexOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_waist_after_system", Codec.pack(arena, m), Codec.pack(arena, waist), wavelength, indexIn, indexOut, out);
            return Codec.unpack(out, Waist.class);
        }
    }
    /**
     * Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.
     * @param m the system matrix. All elements are finite.
     * @param waist the waist before the system: its radius and its position.
     * @param wavelength vacuum wavelength, in your length unit. Finite and above 0.
     * @param indexIn index before the system, above 0.
     * @param indexOut index after the system, above 0.
     * @return The new waist: its radius and its position.
     */
    public static WaistF32 waistAfterSystem(RayMatrixF32 m, WaistF32 waist, float wavelength, float indexIn, float indexOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_waist_after_system_f32", Codec.pack(arena, m), Codec.pack(arena, waist), wavelength, indexIn, indexOut, out);
            return Codec.unpack(out, WaistF32.class);
        }
    }
    /**
     * Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature mirror curvature, in 1 per your length unit. Finite.
     * @return The g number.
     */
    public static double gParameter(double length, double curvature) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_g_parameter", length, curvature, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature mirror curvature, in 1 per your length unit. Finite.
     * @return The g number.
     */
    public static float gParameter(float length, float curvature) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_g_parameter_f32", length, curvature, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @param wavelength wavelength in the cavity, in the same length unit. Finite and above 0.
     * @return A waist: its radius and its distance from the first mirror.
     */
    public static Waist cavityWaist(double length, double curvature1, double curvature2, double wavelength) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_cavity_waist", length, curvature1, curvature2, wavelength, out);
            return Codec.unpack(out, Waist.class);
        }
    }
    /**
     * Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @param wavelength wavelength in the cavity, in the same length unit. Finite and above 0.
     * @return A waist: its radius and its distance from the first mirror.
     */
    public static WaistF32 cavityWaist(float length, float curvature1, float curvature2, float wavelength) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_cavity_waist_f32", length, curvature1, curvature2, wavelength, out);
            return Codec.unpack(out, WaistF32.class);
        }
    }
    /**
     * Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @return The phase, in radians.
     */
    public static double gouyPhaseOnePass(double length, double curvature1, double curvature2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_gouy_phase_one_pass", length, curvature1, curvature2, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @return The phase, in radians.
     */
    public static float gouyPhaseOnePass(float length, float curvature1, float curvature2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_gouy_phase_one_pass_f32", length, curvature1, curvature2, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.
     * @param curvature1 curvature of the first face, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second face, in 1 per your length unit. Finite.
     * @param thickness thickness on the axis, in your length unit. Finite.
     * @param lensIndex index of the glass, above 0.
     * @param mediumIndex index around the lens, above 0.
     * @return A ray matrix.
     */
    public static RayMatrix thickLensMatrix(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_thick_lens_matrix", curvature1, curvature2, thickness, lensIndex, mediumIndex, out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.
     * @param curvature1 curvature of the first face, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second face, in 1 per your length unit. Finite.
     * @param thickness thickness on the axis, in your length unit. Finite.
     * @param lensIndex index of the glass, above 0.
     * @param mediumIndex index around the lens, above 0.
     * @return A ray matrix.
     */
    public static RayMatrixF32 thickLensMatrix(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_thick_lens_matrix_f32", curvature1, curvature2, thickness, lensIndex, mediumIndex, out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.
     * @param curvature1 curvature of the first face, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second face, in 1 per your length unit. Finite.
     * @param thickness thickness on the axis, in your length unit. Finite.
     * @param lensIndex index of the glass, above 0.
     * @param mediumIndex index around the lens, above 0.
     * @return The focal length, in your length unit.
     */
    public static double thickLensFocalLength(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_thick_lens_focal_length", curvature1, curvature2, thickness, lensIndex, mediumIndex, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.
     * @param curvature1 curvature of the first face, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second face, in 1 per your length unit. Finite.
     * @param thickness thickness on the axis, in your length unit. Finite.
     * @param lensIndex index of the glass, above 0.
     * @param mediumIndex index around the lens, above 0.
     * @return The focal length, in your length unit.
     */
    public static float thickLensFocalLength(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_thick_lens_focal_length_f32", curvature1, curvature2, thickness, lensIndex, mediumIndex, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.
     * @param focalLength focal length, in your length unit. Finite and not 0.
     * @param objectDistance distance from the object to the lens, in the same unit. Finite.
     * @return An image: its distance behind the lens and its magnification.
     */
    public static Image thinLensImage(double focalLength, double objectDistance) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_thin_lens_image", focalLength, objectDistance, out);
            return Codec.unpack(out, Image.class);
        }
    }
    /**
     * Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.
     * @param focalLength focal length, in your length unit. Finite and not 0.
     * @param objectDistance distance from the object to the lens, in the same unit. Finite.
     * @return An image: its distance behind the lens and its magnification.
     */
    public static ImageF32 thinLensImage(float focalLength, float objectDistance) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_thin_lens_image_f32", focalLength, objectDistance, out);
            return Codec.unpack(out, ImageF32.class);
        }
    }
    /**
     * Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.
     * @param m the system matrix. All elements are finite.
     * @param indexIn index in front of the system. Finite and above 0.
     * @param indexOut index behind the system. Finite and above 0.
     * @return The power and the places of the focal, principal and nodal points.
     */
    public static CardinalPoints cardinalPoints(RayMatrix m, double indexIn, double indexOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(56, 8);
            Native.call(arena, "rm_paraxial_cardinal_points", Codec.pack(arena, m), indexIn, indexOut, out);
            return Codec.unpack(out, CardinalPoints.class);
        }
    }
    /**
     * Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.
     * @param m the system matrix. All elements are finite.
     * @param indexIn index in front of the system. Finite and above 0.
     * @param indexOut index behind the system. Finite and above 0.
     * @return The power and the places of the focal, principal and nodal points.
     */
    public static CardinalPointsF32 cardinalPoints(RayMatrixF32 m, float indexIn, float indexOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(28, 8);
            Native.call(arena, "rm_paraxial_cardinal_points_f32", Codec.pack(arena, m), indexIn, indexOut, out);
            return Codec.unpack(out, CardinalPointsF32.class);
        }
    }
    /**
     * Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.
     * @param curvature curvature of the surface, in 1 per your length unit. Finite.
     * @param indexBefore index before the surface, above 0.
     * @param indexAfter index after the surface, above 0.
     * @param marginal the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite.
     * @param chief the chief ray (a ray through the centre of the opening), as height and slope. Finite.
     * @return The five Seidel sums for the surface.
     */
    public static SeidelSums surfaceSeidel(double curvature, double indexBefore, double indexAfter, Ray marginal, Ray chief) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            Native.call(arena, "rm_paraxial_surface_seidel", curvature, indexBefore, indexAfter, Codec.pack(arena, marginal), Codec.pack(arena, chief), out);
            return Codec.unpack(out, SeidelSums.class);
        }
    }
    /**
     * Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.
     * @param curvature curvature of the surface, in 1 per your length unit. Finite.
     * @param indexBefore index before the surface, above 0.
     * @param indexAfter index after the surface, above 0.
     * @param marginal the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite.
     * @param chief the chief ray (a ray through the centre of the opening), as height and slope. Finite.
     * @return The five Seidel sums for the surface.
     */
    public static SeidelSumsF32 surfaceSeidel(float curvature, float indexBefore, float indexAfter, RayF32 marginal, RayF32 chief) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 8);
            Native.call(arena, "rm_paraxial_surface_seidel_f32", curvature, indexBefore, indexAfter, Codec.pack(arena, marginal), Codec.pack(arena, chief), out);
            return Codec.unpack(out, SeidelSumsF32.class);
        }
    }
    /**
     * Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.
     * @param length length of the rod, in your length unit. Finite.
     * @param gradient strength of the index change, in 1 per your length unit. Finite.
     * @return A ray matrix.
     */
    public static RayMatrix grinMedium(double length, double gradient) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_grin_medium", length, gradient, out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.
     * @param length length of the rod, in your length unit. Finite.
     * @param gradient strength of the index change, in 1 per your length unit. Finite.
     * @return A ray matrix.
     */
    public static RayMatrixF32 grinMedium(float length, float gradient) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_grin_medium_f32", length, gradient, out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.
     * @param curvature one divided by the radius, in 1 per your length unit. Finite.
     * @param indexBefore index before the surface, above 0.
     * @param indexAfter index after the surface, above 0.
     * @param ray the height and the tangent of the slope angle. Both are finite.
     * @return A ray after the surface.
     */
    public static Ray realRefract(double curvature, double indexBefore, double indexAfter, Ray ray) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_real_refract", curvature, indexBefore, indexAfter, Codec.pack(arena, ray), out);
            return Codec.unpack(out, Ray.class);
        }
    }
    /**
     * Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.
     * @param curvature one divided by the radius, in 1 per your length unit. Finite.
     * @param indexBefore index before the surface, above 0.
     * @param indexAfter index after the surface, above 0.
     * @param ray the height and the tangent of the slope angle. Both are finite.
     * @return A ray after the surface.
     */
    public static RayF32 realRefract(float curvature, float indexBefore, float indexAfter, RayF32 ray) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_real_refract_f32", curvature, indexBefore, indexAfter, Codec.pack(arena, ray), out);
            return Codec.unpack(out, RayF32.class);
        }
    }
    /**
     * Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.
     * @param distance length of the gap, in your length unit. Finite.
     * @param ray the height and the tangent of the slope angle. Both are finite.
     * @return A ray at the end of the gap.
     */
    public static Ray realTransfer(double distance, Ray ray) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_real_transfer", distance, Codec.pack(arena, ray), out);
            return Codec.unpack(out, Ray.class);
        }
    }
    /**
     * Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.
     * @param distance length of the gap, in your length unit. Finite.
     * @param ray the height and the tangent of the slope angle. Both are finite.
     * @return A ray at the end of the gap.
     */
    public static RayF32 realTransfer(float distance, RayF32 ray) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_real_transfer_f32", distance, Codec.pack(arena, ray), out);
            return Codec.unpack(out, RayF32.class);
        }
    }
    /**
     * Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.
     * @param indexD index at the yellow d line. Finite and above 0.
     * @param indexF index at the blue F line. Finite and above 0.
     * @param indexC index at the red C line. Finite and above 0, and not equal to `index_f`.
     * @return The Abbe number. A high number means little colour spread.
     */
    public static double abbeNumber(double indexD, double indexF, double indexC) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_abbe_number", indexD, indexF, indexC, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.
     * @param indexD index at the yellow d line. Finite and above 0.
     * @param indexF index at the blue F line. Finite and above 0.
     * @param indexC index at the red C line. Finite and above 0, and not equal to `index_f`.
     * @return The Abbe number. A high number means little colour spread.
     */
    public static float abbeNumber(float indexD, float indexF, float indexC) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_abbe_number_f32", indexD, indexF, indexC, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.
     * @param indexShort index at the shorter wavelength. Finite and above 0.
     * @param indexLong index at the longer wavelength. Finite and above 0.
     * @param indexF index at the F line. Finite and above 0.
     * @param indexC index at the C line. Finite and above 0, and not equal to `index_f`.
     * @return The partial dispersion, a number without a unit.
     */
    public static double partialDispersion(double indexShort, double indexLong, double indexF, double indexC) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_partial_dispersion", indexShort, indexLong, indexF, indexC, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.
     * @param indexShort index at the shorter wavelength. Finite and above 0.
     * @param indexLong index at the longer wavelength. Finite and above 0.
     * @param indexF index at the F line. Finite and above 0.
     * @param indexC index at the C line. Finite and above 0, and not equal to `index_f`.
     * @return The partial dispersion, a number without a unit.
     */
    public static float partialDispersion(float indexShort, float indexLong, float indexF, float indexC) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_partial_dispersion_f32", indexShort, indexLong, indexF, indexC, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.
     * @param focalLength focal length, in your length unit. Finite and not 0.
     * @param abbe Abbe number of the glass. Finite and not 0.
     * @return The focus shift, in your length unit.
     */
    public static double axialColour(double focalLength, double abbe) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_axial_colour", focalLength, abbe, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.
     * @param focalLength focal length, in your length unit. Finite and not 0.
     * @param abbe Abbe number of the glass. Finite and not 0.
     * @return The focus shift, in your length unit.
     */
    public static float axialColour(float focalLength, float abbe) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_axial_colour_f32", focalLength, abbe, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.
     * @param focalLength focal length of the pair, in your length unit. Finite and not 0.
     * @param partial1 partial dispersion of the first glass. Finite.
     * @param abbe1 Abbe number of the first glass. Finite and not 0.
     * @param partial2 partial dispersion of the second glass. Finite.
     * @param abbe2 Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.
     * @return The focus shift that stays, in your length unit.
     */
    public static double secondarySpectrum(double focalLength, double partial1, double abbe1, double partial2, double abbe2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_secondary_spectrum", focalLength, partial1, abbe1, partial2, abbe2, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.
     * @param focalLength focal length of the pair, in your length unit. Finite and not 0.
     * @param partial1 partial dispersion of the first glass. Finite.
     * @param abbe1 Abbe number of the first glass. Finite and not 0.
     * @param partial2 partial dispersion of the second glass. Finite.
     * @param abbe2 Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.
     * @return The focus shift that stays, in your length unit.
     */
    public static float secondarySpectrum(float focalLength, float partial1, float abbe1, float partial2, float abbe2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_secondary_spectrum_f32", focalLength, partial1, abbe1, partial2, abbe2, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.
     * @param sums the five Seidel sums for the first stop place. Finite.
     * @param e the stop shift, a number without a unit. Finite.
     * @return The five Seidel sums for the new stop place.
     */
    public static SeidelSums stopShiftSeidel(SeidelSums sums, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            Native.call(arena, "rm_paraxial_stop_shift_seidel", Codec.pack(arena, sums), e, out);
            return Codec.unpack(out, SeidelSums.class);
        }
    }
    /**
     * Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.
     * @param sums the five Seidel sums for the first stop place. Finite.
     * @param e the stop shift, a number without a unit. Finite.
     * @return The five Seidel sums for the new stop place.
     */
    public static SeidelSumsF32 stopShiftSeidel(SeidelSumsF32 sums, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 8);
            Native.call(arena, "rm_paraxial_stop_shift_seidel_f32", Codec.pack(arena, sums), e, out);
            return Codec.unpack(out, SeidelSumsF32.class);
        }
    }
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
    public static SeidelSums thinLensSeidel(double power, double lensIndex, double shape, double position, double height, double lagrange) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            Native.call(arena, "rm_paraxial_thin_lens_seidel", power, lensIndex, shape, position, height, lagrange, out);
            return Codec.unpack(out, SeidelSums.class);
        }
    }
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
    public static SeidelSumsF32 thinLensSeidel(float power, float lensIndex, float shape, float position, float height, float lagrange) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 8);
            Native.call(arena, "rm_paraxial_thin_lens_seidel_f32", power, lensIndex, shape, position, height, lagrange, out);
            return Codec.unpack(out, SeidelSumsF32.class);
        }
    }
    /**
     * Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.
     * @param lensIndex index of the glass. Finite and above 1.
     * @param position the object position factor. Finite.
     * @return The shape factor of the best lens.
     */
    public static double bestFormShape(double lensIndex, double position) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_best_form_shape", lensIndex, position, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.
     * @param lensIndex index of the glass. Finite and above 1.
     * @param position the object position factor. Finite.
     * @return The shape factor of the best lens.
     */
    public static float bestFormShape(float lensIndex, float position) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_best_form_shape_f32", lensIndex, position, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.
     * @param q1 the q parameter of the first beam.
     * @param q2 the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.
     * @return A number from 0 to 1. A value of 1 means a perfect fit.
     */
    public static double modeOverlap(Complex q1, Complex q2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_mode_overlap", Codec.pack(arena, q1), Codec.pack(arena, q2), out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.
     * @param q1 the q parameter of the first beam.
     * @param q2 the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.
     * @return A number from 0 to 1. A value of 1 means a perfect fit.
     */
    public static float modeOverlap(ComplexF32 q1, ComplexF32 q2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_mode_overlap_f32", Codec.pack(arena, q1), Codec.pack(arena, q2), out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.
     * @param m the system matrix, from the object plane to the image plane. All elements are finite.
     * @param objectDistance distance from the front of the system to the object, in your length unit. Finite.
     * @return An image: its distance and its magnification.
     */
    public static Image systemImage(RayMatrix m, double objectDistance) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_system_image", Codec.pack(arena, m), objectDistance, out);
            return Codec.unpack(out, Image.class);
        }
    }
    /**
     * Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.
     * @param m the system matrix, from the object plane to the image plane. All elements are finite.
     * @param objectDistance distance from the front of the system to the object, in your length unit. Finite.
     * @return An image: its distance and its magnification.
     */
    public static ImageF32 systemImage(RayMatrixF32 m, float objectDistance) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_system_image_f32", Codec.pack(arena, m), objectDistance, out);
            return Codec.unpack(out, ImageF32.class);
        }
    }
    /**
     * Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.
     * @param power the power of the system, in 1 per your length unit. Finite and not 0.
     * @param frontPrincipalPoint place of the front principal point, in your length unit. Finite.
     * @param backPrincipalPoint place of the back principal point, in the same unit. Finite.
     * @param indexIn index in front. Finite and above 0.
     * @param indexOut index behind. Finite and above 0.
     * @return A ray matrix.
     */
    public static RayMatrix matrixFromCardinal(double power, double frontPrincipalPoint, double backPrincipalPoint, double indexIn, double indexOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_matrix_from_cardinal", power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut, out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.
     * @param power the power of the system, in 1 per your length unit. Finite and not 0.
     * @param frontPrincipalPoint place of the front principal point, in your length unit. Finite.
     * @param backPrincipalPoint place of the back principal point, in the same unit. Finite.
     * @param indexIn index in front. Finite and above 0.
     * @param indexOut index behind. Finite and above 0.
     * @return A ray matrix.
     */
    public static RayMatrixF32 matrixFromCardinal(float power, float frontPrincipalPoint, float backPrincipalPoint, float indexIn, float indexOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_matrix_from_cardinal_f32", power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut, out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return A number. The cavity is stable when its size is below 1.
     */
    public static double roundTripStability(RayMatrix m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_round_trip_stability", Codec.pack(arena, m), out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return A number. The cavity is stable when its size is below 1.
     */
    public static float roundTripStability(RayMatrixF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_round_trip_stability_f32", Codec.pack(arena, m), out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return The q parameter of the repeating beam, a complex number.
     */
    public static Complex roundTripQ(RayMatrix m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_round_trip_q", Codec.pack(arena, m), out);
            return Codec.unpack(out, Complex.class);
        }
    }
    /**
     * Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return The q parameter of the repeating beam, a complex number.
     */
    public static ComplexF32 roundTripQ(RayMatrixF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_round_trip_q_f32", Codec.pack(arena, m), out);
            return Codec.unpack(out, ComplexF32.class);
        }
    }
    /**
     * Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return The phase, in radians.
     */
    public static double roundTripGouy(RayMatrix m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_round_trip_gouy", Codec.pack(arena, m), out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.
     * @param m the matrix of one full round trip. All elements are finite.
     * @return The phase, in radians.
     */
    public static float roundTripGouy(RayMatrixF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_round_trip_gouy_f32", Codec.pack(arena, m), out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @param m2 the M squared value. Finite and at least 1.
     * @return The Rayleigh range, in your length unit.
     */
    public static double rayleighRangeM2(double waistRadius, double wavelength, double index, double m2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_rayleigh_range_m2", waistRadius, wavelength, index, m2, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @param m2 the M squared value. Finite and at least 1.
     * @return The Rayleigh range, in your length unit.
     */
    public static float rayleighRangeM2(float waistRadius, float wavelength, float index, float m2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_rayleigh_range_m2_f32", waistRadius, wavelength, index, m2, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @param m2 the M squared value. Finite and at least 1.
     * @return The half angle, in radians.
     */
    public static double divergenceHalfAngleM2(double waistRadius, double wavelength, double index, double m2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_divergence_half_angle_m2", waistRadius, wavelength, index, m2, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.
     * @param waistRadius radius of the waist, in your length unit. Finite and above 0.
     * @param wavelength vacuum wavelength, in the same unit. Finite and above 0.
     * @param index refractive index. Finite and above 0.
     * @param m2 the M squared value. Finite and at least 1.
     * @return The half angle, in radians.
     */
    public static float divergenceHalfAngleM2(float waistRadius, float wavelength, float index, float m2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_divergence_half_angle_m2_f32", waistRadius, wavelength, index, m2, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @param m mode number across, a whole number of 0 or more.
     * @param n mode number up and down, a whole number of 0 or more.
     * @return The phase, in radians.
     */
    public static double gouyPhaseHermiteGauss(double rayleighRange, double z, int m, int n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_gouy_phase_hermite_gauss", rayleighRange, z, m, n, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @param m mode number across, a whole number of 0 or more.
     * @param n mode number up and down, a whole number of 0 or more.
     * @return The phase, in radians.
     */
    public static float gouyPhaseHermiteGauss(float rayleighRange, float z, int m, int n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_gouy_phase_hermite_gauss_f32", rayleighRange, z, m, n, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @param p ring number, a whole number of 0 or more.
     * @param l twist number, any whole number.
     * @return The phase, in radians.
     */
    public static double gouyPhaseLaguerreGauss(double rayleighRange, double z, int p, int l) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_gouy_phase_laguerre_gauss", rayleighRange, z, p, l, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.
     * @param rayleighRange the Rayleigh range, in your length unit. Finite and above 0.
     * @param z distance from the waist, in the same unit. Finite.
     * @param p ring number, a whole number of 0 or more.
     * @param l twist number, any whole number.
     * @return The phase, in radians.
     */
    public static float gouyPhaseLaguerreGauss(float rayleighRange, float z, int p, int l) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_gouy_phase_laguerre_gauss_f32", rayleighRange, z, p, l, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.
     * @param m the matrix of one pass, with finite elements.
     * @param n the number of passes, a whole number of 0 or more.
     * @return A ray matrix.
     */
    public static RayMatrix matrixPower(RayMatrix m, int n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_matrix_power", Codec.pack(arena, m), n, out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.
     * @param m the matrix of one pass, with finite elements.
     * @param n the number of passes, a whole number of 0 or more.
     * @return A ray matrix.
     */
    public static RayMatrixF32 matrixPower(RayMatrixF32 m, int n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_matrix_power_f32", Codec.pack(arena, m), n, out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @param wavelength wavelength in the cavity, in the same length unit. Finite and above 0.
     * @return Two radii: on the first mirror and on the second mirror.
     */
    public static MirrorSpotRadii mirrorSpotRadii(double length, double curvature1, double curvature2, double wavelength) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_mirror_spot_radii", length, curvature1, curvature2, wavelength, out.asSlice(0, 8), out.asSlice(8, 8));
            return Codec.unpack(out, MirrorSpotRadii.class);
        }
    }
    /**
     * Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.
     * @param length distance between the mirrors, in your length unit. Finite and above 0.
     * @param curvature1 curvature of the first mirror, in 1 per your length unit. Finite.
     * @param curvature2 curvature of the second mirror, in 1 per your length unit. Finite.
     * @param wavelength wavelength in the cavity, in the same length unit. Finite and above 0.
     * @return Two radii: on the first mirror and on the second mirror.
     */
    public static MirrorSpotRadiiF32 mirrorSpotRadii(float length, float curvature1, float curvature2, float wavelength) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_mirror_spot_radii_f32", length, curvature1, curvature2, wavelength, out.asSlice(0, 4), out.asSlice(4, 4));
            return Codec.unpack(out, MirrorSpotRadiiF32.class);
        }
    }
    /**
     * Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.
     * @param waistIn radius of the first waist, in your length unit. Above 0.
     * @param waistOut radius of the wanted waist, in the same unit. Above 0.
     * @param focalLength focal length of the lens, in the same unit. Above 0.
     * @param wavelength vacuum wavelength, in the same unit. Above 0.
     * @param index refractive index. Above 0.
     * @return Two distances: from the first waist to the lens, and from the lens to the new waist.
     */
    public static ModeMatchingDistances modeMatchingDistances(double waistIn, double waistOut, double focalLength, double wavelength, double index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_mode_matching_distances", waistIn, waistOut, focalLength, wavelength, index, out.asSlice(0, 8), out.asSlice(8, 8));
            return Codec.unpack(out, ModeMatchingDistances.class);
        }
    }
    /**
     * Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.
     * @param waistIn radius of the first waist, in your length unit. Above 0.
     * @param waistOut radius of the wanted waist, in the same unit. Above 0.
     * @param focalLength focal length of the lens, in the same unit. Above 0.
     * @param wavelength vacuum wavelength, in the same unit. Above 0.
     * @param index refractive index. Above 0.
     * @return Two distances: from the first waist to the lens, and from the lens to the new waist.
     */
    public static ModeMatchingDistancesF32 modeMatchingDistances(float waistIn, float waistOut, float focalLength, float wavelength, float index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_mode_matching_distances_f32", waistIn, waistOut, focalLength, wavelength, index, out.asSlice(0, 4), out.asSlice(4, 4));
            return Codec.unpack(out, ModeMatchingDistancesF32.class);
        }
    }
    /**
     * Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.
     * @param power the wanted power of the pair, in 1 per your length unit. Finite and not 0.
     * @param abbe1 Abbe number of the first glass. Finite and not 0.
     * @param abbe2 Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.
     * @return Two powers: one for each lens.
     */
    public static AchromatPowers achromatPowers(double power, double abbe1, double abbe2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_achromat_powers", power, abbe1, abbe2, out.asSlice(0, 8), out.asSlice(8, 8));
            return Codec.unpack(out, AchromatPowers.class);
        }
    }
    /**
     * Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.
     * @param power the wanted power of the pair, in 1 per your length unit. Finite and not 0.
     * @param abbe1 Abbe number of the first glass. Finite and not 0.
     * @param abbe2 Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.
     * @return Two powers: one for each lens.
     */
    public static AchromatPowersF32 achromatPowers(float power, float abbe1, float abbe2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_achromat_powers_f32", power, abbe1, abbe2, out.asSlice(0, 4), out.asSlice(4, 4));
            return Codec.unpack(out, AchromatPowersF32.class);
        }
    }
    /**
     * Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.
     * @param curvatures a list with the curvature of each surface, in 1 per your length unit. Finite. (an array; its length goes to the C function)
     * @param indices a list with the index after each surface. Above 0. (an array; its length goes to the C function)
     * @param gaps a list with the distance from each surface to the next one, in your length unit. Finite. (an array; its length goes to the C function)
     * @param marginal the marginal ray at the first surface.
     * @param chief the chief ray at the first surface.
     * @return The five Seidel sums for the whole system.
     */
    public static SeidelSums systemSeidel(double[] curvatures, double[] indices, double[] gaps, Ray marginal, Ray chief) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            Native.call(arena, "rm_paraxial_system_seidel", Codec.pack(arena, curvatures), (long) curvatures.length, Codec.pack(arena, indices), (long) indices.length, Codec.pack(arena, gaps), (long) gaps.length, Codec.pack(arena, marginal), Codec.pack(arena, chief), out);
            return Codec.unpack(out, SeidelSums.class);
        }
    }
    /**
     * Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.
     * @param curvatures a list with the curvature of each surface, in 1 per your length unit. Finite. (an array; its length goes to the C function)
     * @param indices a list with the index after each surface. Above 0. (an array; its length goes to the C function)
     * @param gaps a list with the distance from each surface to the next one, in your length unit. Finite. (an array; its length goes to the C function)
     * @param marginal the marginal ray at the first surface.
     * @param chief the chief ray at the first surface.
     * @return The five Seidel sums for the whole system.
     */
    public static SeidelSumsF32 systemSeidel(float[] curvatures, float[] indices, float[] gaps, RayF32 marginal, RayF32 chief) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 8);
            Native.call(arena, "rm_paraxial_system_seidel_f32", Codec.pack(arena, curvatures), (long) curvatures.length, Codec.pack(arena, indices), (long) indices.length, Codec.pack(arena, gaps), (long) gaps.length, Codec.pack(arena, marginal), Codec.pack(arena, chief), out);
            return Codec.unpack(out, SeidelSumsF32.class);
        }
    }
    /**
     * Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.
     * @param elements a list of matrices in the order that the light meets them. Each element is finite. (an array; its length goes to the C function)
     * @return A ray matrix.
     */
    public static RayMatrix systemMatrix(RayMatrix[] elements) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "rm_paraxial_system_matrix", Codec.pack(arena, elements), (long) elements.length, out);
            return Codec.unpack(out, RayMatrix.class);
        }
    }
    /**
     * Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.
     * @param elements a list of matrices in the order that the light meets them. Each element is finite. (an array; its length goes to the C function)
     * @return A ray matrix.
     */
    public static RayMatrixF32 systemMatrix(RayMatrixF32[] elements) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_system_matrix_f32", Codec.pack(arena, elements), (long) elements.length, out);
            return Codec.unpack(out, RayMatrixF32.class);
        }
    }
    /**
     * Gives the field of a Hermite-Gauss beam at one point: the real and the imaginary part. Use it to add modes or to compare a mode with a measured beam.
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
    public static Complex hermiteGaussAmplitude(int l, int m, double x, double y, double z, double waistRadius, double wavelength, double index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_hermite_gauss_amplitude", l, m, x, y, z, waistRadius, wavelength, index, out);
            return Codec.unpack(out, Complex.class);
        }
    }
    /**
     * Gives the field of a Hermite-Gauss beam at one point: the real and the imaginary part. Use it to add modes or to compare a mode with a measured beam.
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
    public static ComplexF32 hermiteGaussAmplitude(int l, int m, float x, float y, float z, float waistRadius, float wavelength, float index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_hermite_gauss_amplitude_f32", l, m, x, y, z, waistRadius, wavelength, index, out);
            return Codec.unpack(out, ComplexF32.class);
        }
    }
    /**
     * Gives the intensity of a Hermite-Gauss beam at one point. Use it to plot the pattern of a mode.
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
    public static double hermiteGaussIntensity(int l, int m, double x, double y, double z, double waistRadius, double wavelength, double index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_hermite_gauss_intensity", l, m, x, y, z, waistRadius, wavelength, index, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Gives the intensity of a Hermite-Gauss beam at one point. Use it to plot the pattern of a mode.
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
    public static float hermiteGaussIntensity(int l, int m, float x, float y, float z, float waistRadius, float wavelength, float index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_hermite_gauss_intensity_f32", l, m, x, y, z, waistRadius, wavelength, index, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Gives the field of a Laguerre-Gauss beam at one point: the real and the imaginary part. Use it for beams with a ring pattern or a twisting phase.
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
    public static Complex laguerreGaussAmplitude(int p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_laguerre_gauss_amplitude", p, l, r, phi, z, waistRadius, wavelength, index, out);
            return Codec.unpack(out, Complex.class);
        }
    }
    /**
     * Gives the field of a Laguerre-Gauss beam at one point: the real and the imaginary part. Use it for beams with a ring pattern or a twisting phase.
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
    public static ComplexF32 laguerreGaussAmplitude(int p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_laguerre_gauss_amplitude_f32", p, l, r, phi, z, waistRadius, wavelength, index, out);
            return Codec.unpack(out, ComplexF32.class);
        }
    }
    /**
     * Gives the intensity of a Laguerre-Gauss beam at one point. Use it to plot the rings of a mode.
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
    public static double laguerreGaussIntensity(int p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_laguerre_gauss_intensity", p, l, r, phi, z, waistRadius, wavelength, index, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /**
     * Gives the intensity of a Laguerre-Gauss beam at one point. Use it to plot the rings of a mode.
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
    public static float laguerreGaussIntensity(int p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            Native.call(arena, "rm_paraxial_laguerre_gauss_intensity_f32", p, l, r, phi, z, waistRadius, wavelength, index, out);
            return out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /**
     * Gives the field of an elliptical Gaussian beam at one point: the real and the imaginary part. Use it when the two axes have different waists or waist positions.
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
    public static Complex ellipticalGaussAmplitude(double x, double y, double z, double waistX, double waistY, double z0X, double z0Y, double wavelength, double index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "rm_paraxial_elliptical_gauss_amplitude", x, y, z, waistX, waistY, z0X, z0Y, wavelength, index, out);
            return Codec.unpack(out, Complex.class);
        }
    }
    /**
     * Gives the field of an elliptical Gaussian beam at one point: the real and the imaginary part. Use it when the two axes have different waists or waist positions.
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
    public static ComplexF32 ellipticalGaussAmplitude(float x, float y, float z, float waistX, float waistY, float z0X, float z0Y, float wavelength, float index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "rm_paraxial_elliptical_gauss_amplitude_f32", x, y, z, waistX, waistY, z0X, z0Y, wavelength, index, out);
            return Codec.unpack(out, ComplexF32.class);
        }
    }
    // overloads for Measured begin (tools/java/gen_uncertain.py)
    /**
     * Calls propagation with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param distance the input distance
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated propagation(Measured distance) {
        return ParaxialUncertain.propagationPropagate(new double[] {distance.value()},
                new double[] {distance.stdDev()}, null);
    }
    /**
     * Calls thinLens with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param focalLength the input focal_length
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thinLens(Measured focalLength) {
        return ParaxialUncertain.thinLensPropagate(new double[] {focalLength.value()},
                new double[] {focalLength.stdDev()}, null);
    }
    /**
     * Calls curvedMirror with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param curvature the input curvature
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated curvedMirror(Measured curvature) {
        return ParaxialUncertain.curvedMirrorPropagate(new double[] {curvature.value()},
                new double[] {curvature.stdDev()}, null);
    }
    /**
     * Calls curvedInterface with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param curvature the input curvature
     * @param indexBefore the input index_before
     * @param indexAfter the input index_after
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated curvedInterface(Measured curvature, Measured indexBefore, Measured indexAfter) {
        return ParaxialUncertain.curvedInterfacePropagate(new double[] {curvature.value(), indexBefore.value(), indexAfter.value()},
                new double[] {curvature.stdDev(), indexBefore.stdDev(), indexAfter.stdDev()}, null);
    }
    /**
     * Calls grinMedium with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param length the input length
     * @param gradient the input gradient
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated grinMedium(Measured length, Measured gradient) {
        return ParaxialUncertain.grinMediumPropagate(new double[] {length.value(), gradient.value()},
                new double[] {length.stdDev(), gradient.stdDev()}, null);
    }
    /**
     * Calls realTransfer with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param distance the input distance
     * @param rayHeight the input ray.height
     * @param raySlope the input ray.slope
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated realTransfer(Measured distance, Measured rayHeight, Measured raySlope) {
        return ParaxialUncertain.realTransferPropagate(new double[] {distance.value(), rayHeight.value(), raySlope.value()},
                new double[] {distance.stdDev(), rayHeight.stdDev(), raySlope.stdDev()}, null);
    }
    /**
     * Calls realRefract with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param curvature the input curvature
     * @param indexBefore the input index_before
     * @param indexAfter the input index_after
     * @param rayHeight the input ray.height
     * @param raySlope the input ray.slope
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated realRefract(Measured curvature, Measured indexBefore, Measured indexAfter, Measured rayHeight, Measured raySlope) {
        return ParaxialUncertain.realRefractPropagate(new double[] {curvature.value(), indexBefore.value(), indexAfter.value(), rayHeight.value(), raySlope.value()},
                new double[] {curvature.stdDev(), indexBefore.stdDev(), indexAfter.stdDev(), rayHeight.stdDev(), raySlope.stdDev()}, null);
    }
    /**
     * Calls rayleighRange with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param waistRadius the input waist_radius
     * @param wavelength the input wavelength
     * @param index the input index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated rayleighRange(Measured waistRadius, Measured wavelength, Measured index) {
        return ParaxialUncertain.rayleighRangePropagate(new double[] {waistRadius.value(), wavelength.value(), index.value()},
                new double[] {waistRadius.stdDev(), wavelength.stdDev(), index.stdDev()}, null);
    }
    /**
     * Calls beamRadius with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param waistRadius the input waist_radius
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated beamRadius(Measured waistRadius, Measured rayleighRange, Measured z) {
        return ParaxialUncertain.beamRadiusPropagate(new double[] {waistRadius.value(), rayleighRange.value(), z.value()},
                new double[] {waistRadius.stdDev(), rayleighRange.stdDev(), z.stdDev()}, null);
    }
    /**
     * Calls wavefrontCurvature with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated wavefrontCurvature(Measured rayleighRange, Measured z) {
        return ParaxialUncertain.wavefrontCurvaturePropagate(new double[] {rayleighRange.value(), z.value()},
                new double[] {rayleighRange.stdDev(), z.stdDev()}, null);
    }
    /**
     * Calls gouyPhase with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gouyPhase(Measured rayleighRange, Measured z) {
        return ParaxialUncertain.gouyPhasePropagate(new double[] {rayleighRange.value(), z.value()},
                new double[] {rayleighRange.stdDev(), z.stdDev()}, null);
    }
    /**
     * Calls divergenceHalfAngle with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param waistRadius the input waist_radius
     * @param wavelength the input wavelength
     * @param index the input index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated divergenceHalfAngle(Measured waistRadius, Measured wavelength, Measured index) {
        return ParaxialUncertain.divergenceHalfAnglePropagate(new double[] {waistRadius.value(), wavelength.value(), index.value()},
                new double[] {waistRadius.stdDev(), wavelength.stdDev(), index.stdDev()}, null);
    }
    /**
     * Calls waistFromBeam with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param beamRadius the input beam_radius
     * @param curvature the input curvature
     * @param wavelength the input wavelength
     * @param index the input index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated waistFromBeam(Measured beamRadius, Measured curvature, Measured wavelength, Measured index) {
        return ParaxialUncertain.waistFromBeamPropagate(new double[] {beamRadius.value(), curvature.value(), wavelength.value(), index.value()},
                new double[] {beamRadius.stdDev(), curvature.stdDev(), wavelength.stdDev(), index.stdDev()}, null);
    }
    /**
     * Calls rayleighRangeM2 with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param waistRadius the input waist_radius
     * @param wavelength the input wavelength
     * @param index the input index
     * @param m2 the input m2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated rayleighRangeM2(Measured waistRadius, Measured wavelength, Measured index, Measured m2) {
        return ParaxialUncertain.rayleighRangeM2Propagate(new double[] {waistRadius.value(), wavelength.value(), index.value(), m2.value()},
                new double[] {waistRadius.stdDev(), wavelength.stdDev(), index.stdDev(), m2.stdDev()}, null);
    }
    /**
     * Calls divergenceHalfAngleM2 with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param waistRadius the input waist_radius
     * @param wavelength the input wavelength
     * @param index the input index
     * @param m2 the input m2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated divergenceHalfAngleM2(Measured waistRadius, Measured wavelength, Measured index, Measured m2) {
        return ParaxialUncertain.divergenceHalfAngleM2Propagate(new double[] {waistRadius.value(), wavelength.value(), index.value(), m2.value()},
                new double[] {waistRadius.stdDev(), wavelength.stdDev(), index.stdDev(), m2.stdDev()}, null);
    }
    /**
     * Calls gouyPhaseHermiteGauss with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @param m an exact integer input
     * @param n an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gouyPhaseHermiteGauss(Measured rayleighRange, Measured z, int m, int n) {
        return ParaxialUncertain.gouyPhaseHermiteGaussPropagate(new double[] {rayleighRange.value(), z.value()},
                new double[] {rayleighRange.stdDev(), z.stdDev()}, null, m, n);
    }
    /**
     * Calls gouyPhaseLaguerreGauss with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rayleighRange the input rayleigh_range
     * @param z the input z
     * @param p an exact integer input
     * @param l an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gouyPhaseLaguerreGauss(Measured rayleighRange, Measured z, int p, int l) {
        return ParaxialUncertain.gouyPhaseLaguerreGaussPropagate(new double[] {rayleighRange.value(), z.value()},
                new double[] {rayleighRange.stdDev(), z.stdDev()}, null, p, l);
    }
    /**
     * Calls waistAfterSystem with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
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
    public static Propagated waistAfterSystem(Measured mA, Measured mB, Measured mC, Measured mD, Measured waistRadius, Measured waistPosition, Measured wavelength, Measured indexIn, Measured indexOut) {
        return ParaxialUncertain.waistAfterSystemPropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value(), waistRadius.value(), waistPosition.value(), wavelength.value(), indexIn.value(), indexOut.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev(), waistRadius.stdDev(), waistPosition.stdDev(), wavelength.stdDev(), indexIn.stdDev(), indexOut.stdDev()}, null);
    }
    /**
     * Calls modeMatchingDistances with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param waistIn the input waist_in
     * @param waistOut the input waist_out
     * @param focalLength the input focal_length
     * @param wavelength the input wavelength
     * @param index the input index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated modeMatchingDistances(Measured waistIn, Measured waistOut, Measured focalLength, Measured wavelength, Measured index) {
        return ParaxialUncertain.modeMatchingDistancesPropagate(new double[] {waistIn.value(), waistOut.value(), focalLength.value(), wavelength.value(), index.value()},
                new double[] {waistIn.stdDev(), waistOut.stdDev(), focalLength.stdDev(), wavelength.stdDev(), index.stdDev()}, null);
    }
    /**
     * Calls systemImage with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param objectDistance the input object_distance
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated systemImage(Measured mA, Measured mB, Measured mC, Measured mD, Measured objectDistance) {
        return ParaxialUncertain.systemImagePropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value(), objectDistance.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev(), objectDistance.stdDev()}, null);
    }
    /**
     * Calls cardinalPoints with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param indexIn the input index_in
     * @param indexOut the input index_out
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated cardinalPoints(Measured mA, Measured mB, Measured mC, Measured mD, Measured indexIn, Measured indexOut) {
        return ParaxialUncertain.cardinalPointsPropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value(), indexIn.value(), indexOut.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev(), indexIn.stdDev(), indexOut.stdDev()}, null);
    }
    /**
     * Calls matrixFromCardinal with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param power the input power
     * @param frontPrincipalPoint the input front_principal_point
     * @param backPrincipalPoint the input back_principal_point
     * @param indexIn the input index_in
     * @param indexOut the input index_out
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated matrixFromCardinal(Measured power, Measured frontPrincipalPoint, Measured backPrincipalPoint, Measured indexIn, Measured indexOut) {
        return ParaxialUncertain.matrixFromCardinalPropagate(new double[] {power.value(), frontPrincipalPoint.value(), backPrincipalPoint.value(), indexIn.value(), indexOut.value()},
                new double[] {power.stdDev(), frontPrincipalPoint.stdDev(), backPrincipalPoint.stdDev(), indexIn.stdDev(), indexOut.stdDev()}, null);
    }
    /**
     * Calls gParameter with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param length the input length
     * @param curvature the input curvature
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gParameter(Measured length, Measured curvature) {
        return ParaxialUncertain.gParameterPropagate(new double[] {length.value(), curvature.value()},
                new double[] {length.stdDev(), curvature.stdDev()}, null);
    }
    /**
     * Calls gouyPhaseOnePass with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param length the input length
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated gouyPhaseOnePass(Measured length, Measured curvature1, Measured curvature2) {
        return ParaxialUncertain.gouyPhaseOnePassPropagate(new double[] {length.value(), curvature1.value(), curvature2.value()},
                new double[] {length.stdDev(), curvature1.stdDev(), curvature2.stdDev()}, null);
    }
    /**
     * Calls cavityWaist with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param length the input length
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @param wavelength the input wavelength
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated cavityWaist(Measured length, Measured curvature1, Measured curvature2, Measured wavelength) {
        return ParaxialUncertain.cavityWaistPropagate(new double[] {length.value(), curvature1.value(), curvature2.value(), wavelength.value()},
                new double[] {length.stdDev(), curvature1.stdDev(), curvature2.stdDev(), wavelength.stdDev()}, null);
    }
    /**
     * Calls mirrorSpotRadii with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param length the input length
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @param wavelength the input wavelength
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated mirrorSpotRadii(Measured length, Measured curvature1, Measured curvature2, Measured wavelength) {
        return ParaxialUncertain.mirrorSpotRadiiPropagate(new double[] {length.value(), curvature1.value(), curvature2.value(), wavelength.value()},
                new double[] {length.stdDev(), curvature1.stdDev(), curvature2.stdDev(), wavelength.stdDev()}, null);
    }
    /**
     * Calls thickLensMatrix with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @param thickness the input thickness
     * @param lensIndex the input lens_index
     * @param mediumIndex the input medium_index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thickLensMatrix(Measured curvature1, Measured curvature2, Measured thickness, Measured lensIndex, Measured mediumIndex) {
        return ParaxialUncertain.thickLensMatrixPropagate(new double[] {curvature1.value(), curvature2.value(), thickness.value(), lensIndex.value(), mediumIndex.value()},
                new double[] {curvature1.stdDev(), curvature2.stdDev(), thickness.stdDev(), lensIndex.stdDev(), mediumIndex.stdDev()}, null);
    }
    /**
     * Calls thickLensFocalLength with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param curvature1 the input curvature_1
     * @param curvature2 the input curvature_2
     * @param thickness the input thickness
     * @param lensIndex the input lens_index
     * @param mediumIndex the input medium_index
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thickLensFocalLength(Measured curvature1, Measured curvature2, Measured thickness, Measured lensIndex, Measured mediumIndex) {
        return ParaxialUncertain.thickLensFocalLengthPropagate(new double[] {curvature1.value(), curvature2.value(), thickness.value(), lensIndex.value(), mediumIndex.value()},
                new double[] {curvature1.stdDev(), curvature2.stdDev(), thickness.stdDev(), lensIndex.stdDev(), mediumIndex.stdDev()}, null);
    }
    /**
     * Calls thinLensImage with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param focalLength the input focal_length
     * @param objectDistance the input object_distance
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thinLensImage(Measured focalLength, Measured objectDistance) {
        return ParaxialUncertain.thinLensImagePropagate(new double[] {focalLength.value(), objectDistance.value()},
                new double[] {focalLength.stdDev(), objectDistance.stdDev()}, null);
    }
    /**
     * Calls abbeNumber with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param indexD the input index_d
     * @param indexF the input index_f
     * @param indexC the input index_c
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated abbeNumber(Measured indexD, Measured indexF, Measured indexC) {
        return ParaxialUncertain.abbeNumberPropagate(new double[] {indexD.value(), indexF.value(), indexC.value()},
                new double[] {indexD.stdDev(), indexF.stdDev(), indexC.stdDev()}, null);
    }
    /**
     * Calls partialDispersion with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param indexShort the input index_short
     * @param indexLong the input index_long
     * @param indexF the input index_f
     * @param indexC the input index_c
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated partialDispersion(Measured indexShort, Measured indexLong, Measured indexF, Measured indexC) {
        return ParaxialUncertain.partialDispersionPropagate(new double[] {indexShort.value(), indexLong.value(), indexF.value(), indexC.value()},
                new double[] {indexShort.stdDev(), indexLong.stdDev(), indexF.stdDev(), indexC.stdDev()}, null);
    }
    /**
     * Calls axialColour with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param focalLength the input focal_length
     * @param abbe the input abbe
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated axialColour(Measured focalLength, Measured abbe) {
        return ParaxialUncertain.axialColourPropagate(new double[] {focalLength.value(), abbe.value()},
                new double[] {focalLength.stdDev(), abbe.stdDev()}, null);
    }
    /**
     * Calls achromatPowers with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param power the input power
     * @param abbe1 the input abbe_1
     * @param abbe2 the input abbe_2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated achromatPowers(Measured power, Measured abbe1, Measured abbe2) {
        return ParaxialUncertain.achromatPowersPropagate(new double[] {power.value(), abbe1.value(), abbe2.value()},
                new double[] {power.stdDev(), abbe1.stdDev(), abbe2.stdDev()}, null);
    }
    /**
     * Calls secondarySpectrum with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param focalLength the input focal_length
     * @param partial1 the input partial_1
     * @param abbe1 the input abbe_1
     * @param partial2 the input partial_2
     * @param abbe2 the input abbe_2
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated secondarySpectrum(Measured focalLength, Measured partial1, Measured abbe1, Measured partial2, Measured abbe2) {
        return ParaxialUncertain.secondarySpectrumPropagate(new double[] {focalLength.value(), partial1.value(), abbe1.value(), partial2.value(), abbe2.value()},
                new double[] {focalLength.stdDev(), partial1.stdDev(), abbe1.stdDev(), partial2.stdDev(), abbe2.stdDev()}, null);
    }
    /**
     * Calls surfaceSeidel with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param curvature the input curvature
     * @param indexBefore the input index_before
     * @param indexAfter the input index_after
     * @param marginalHeight the input marginal.height
     * @param marginalSlope the input marginal.slope
     * @param chiefHeight the input chief.height
     * @param chiefSlope the input chief.slope
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated surfaceSeidel(Measured curvature, Measured indexBefore, Measured indexAfter, Measured marginalHeight, Measured marginalSlope, Measured chiefHeight, Measured chiefSlope) {
        return ParaxialUncertain.surfaceSeidelPropagate(new double[] {curvature.value(), indexBefore.value(), indexAfter.value(), marginalHeight.value(), marginalSlope.value(), chiefHeight.value(), chiefSlope.value()},
                new double[] {curvature.stdDev(), indexBefore.stdDev(), indexAfter.stdDev(), marginalHeight.stdDev(), marginalSlope.stdDev(), chiefHeight.stdDev(), chiefSlope.stdDev()}, null);
    }
    /**
     * Calls stopShiftSeidel with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param sumsSpherical the input sums.spherical
     * @param sumsComa the input sums.coma
     * @param sumsAstigmatism the input sums.astigmatism
     * @param sumsPetzval the input sums.petzval
     * @param sumsDistortion the input sums.distortion
     * @param e the input e
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated stopShiftSeidel(Measured sumsSpherical, Measured sumsComa, Measured sumsAstigmatism, Measured sumsPetzval, Measured sumsDistortion, Measured e) {
        return ParaxialUncertain.stopShiftSeidelPropagate(new double[] {sumsSpherical.value(), sumsComa.value(), sumsAstigmatism.value(), sumsPetzval.value(), sumsDistortion.value(), e.value()},
                new double[] {sumsSpherical.stdDev(), sumsComa.stdDev(), sumsAstigmatism.stdDev(), sumsPetzval.stdDev(), sumsDistortion.stdDev(), e.stdDev()}, null);
    }
    /**
     * Calls thinLensSeidel with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param power the input power
     * @param lensIndex the input lens_index
     * @param shape the input shape
     * @param position the input position
     * @param height the input height
     * @param lagrange the input lagrange
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated thinLensSeidel(Measured power, Measured lensIndex, Measured shape, Measured position, Measured height, Measured lagrange) {
        return ParaxialUncertain.thinLensSeidelPropagate(new double[] {power.value(), lensIndex.value(), shape.value(), position.value(), height.value(), lagrange.value()},
                new double[] {power.stdDev(), lensIndex.stdDev(), shape.stdDev(), position.stdDev(), height.stdDev(), lagrange.stdDev()}, null);
    }
    /**
     * Calls bestFormShape with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param lensIndex the input lens_index
     * @param position the input position
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated bestFormShape(Measured lensIndex, Measured position) {
        return ParaxialUncertain.bestFormShapePropagate(new double[] {lensIndex.value(), position.value()},
                new double[] {lensIndex.stdDev(), position.stdDev()}, null);
    }
    /**
     * Calls compose with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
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
    public static Propagated compose(Measured secondA, Measured secondB, Measured secondC, Measured secondD, Measured firstA, Measured firstB, Measured firstC, Measured firstD) {
        return ParaxialUncertain.composePropagate(new double[] {secondA.value(), secondB.value(), secondC.value(), secondD.value(), firstA.value(), firstB.value(), firstC.value(), firstD.value()},
                new double[] {secondA.stdDev(), secondB.stdDev(), secondC.stdDev(), secondD.stdDev(), firstA.stdDev(), firstB.stdDev(), firstC.stdDev(), firstD.stdDev()}, null);
    }
    /**
     * Calls traceRay with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param rayHeight the input ray.height
     * @param raySlope the input ray.slope
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated traceRay(Measured mA, Measured mB, Measured mC, Measured mD, Measured rayHeight, Measured raySlope) {
        return ParaxialUncertain.traceRayPropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value(), rayHeight.value(), raySlope.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev(), rayHeight.stdDev(), raySlope.stdDev()}, null);
    }
    /**
     * Calls determinant with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated determinant(Measured mA, Measured mB, Measured mC, Measured mD) {
        return ParaxialUncertain.determinantPropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev()}, null);
    }
    /**
     * Calls matrixPower with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param n an exact integer input
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated matrixPower(Measured mA, Measured mB, Measured mC, Measured mD, int n) {
        return ParaxialUncertain.matrixPowerPropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev()}, null, n);
    }
    /**
     * Calls transformQ with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @param qRe the input q.re
     * @param qIm the input q.im
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated transformQ(Measured mA, Measured mB, Measured mC, Measured mD, Measured qRe, Measured qIm) {
        return ParaxialUncertain.transformQPropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value(), qRe.value(), qIm.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev(), qRe.stdDev(), qIm.stdDev()}, null);
    }
    /**
     * Calls modeOverlap with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param q1Re the input q1.re
     * @param q1Im the input q1.im
     * @param q2Re the input q2.re
     * @param q2Im the input q2.im
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated modeOverlap(Measured q1Re, Measured q1Im, Measured q2Re, Measured q2Im) {
        return ParaxialUncertain.modeOverlapPropagate(new double[] {q1Re.value(), q1Im.value(), q2Re.value(), q2Im.value()},
                new double[] {q1Re.stdDev(), q1Im.stdDev(), q2Re.stdDev(), q2Im.stdDev()}, null);
    }
    /**
     * Calls roundTripQ with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated roundTripQ(Measured mA, Measured mB, Measured mC, Measured mD) {
        return ParaxialUncertain.roundTripQPropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev()}, null);
    }
    /**
     * Calls roundTripGouy with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated roundTripGouy(Measured mA, Measured mB, Measured mC, Measured mD) {
        return ParaxialUncertain.roundTripGouyPropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev()}, null);
    }
    /**
     * Calls roundTripStability with numbers that have an uncertainty, in the order of the plain method.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param mA the input m.a
     * @param mB the input m.b
     * @param mC the input m.c
     * @param mD the input m.d
     * @return the outputs with standard deviations, the gradient and the warnings
     */
    public static Propagated roundTripStability(Measured mA, Measured mB, Measured mC, Measured mD) {
        return ParaxialUncertain.roundTripStabilityPropagate(new double[] {mA.value(), mB.value(), mC.value(), mD.value()},
                new double[] {mA.stdDev(), mB.stdDev(), mC.stdDev(), mD.stdDev()}, null);
    }
    // overloads for Measured end
}
