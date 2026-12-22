package com.ricemath.paraxial;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.Objects;

/** Copies Java arrays and records to and from native memory. */
final class Codec {
    private Codec() {
    }

    static MemorySegment pack(Arena arena, double[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 8L * v.length), 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_DOUBLE, 0, v.length);
        return s;
    }

    static MemorySegment pack(Arena arena, float[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 4L * v.length), 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_FLOAT, 0, v.length);
        return s;
    }

    static Paraxial.AchromatPowers unpackAchromatPowers(MemorySegment s) {
        return new Paraxial.AchromatPowers(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8));
    }

    static Paraxial.AchromatPowersF32 unpackAchromatPowersF32(MemorySegment s) {
        return new Paraxial.AchromatPowersF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4));
    }

    static MemorySegment pack(Arena arena, Paraxial.CardinalPoints v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(56, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, v.power());
        s.set(ValueLayout.JAVA_DOUBLE, 8, v.frontFocalPoint());
        s.set(ValueLayout.JAVA_DOUBLE, 16, v.backFocalPoint());
        s.set(ValueLayout.JAVA_DOUBLE, 24, v.frontPrincipalPoint());
        s.set(ValueLayout.JAVA_DOUBLE, 32, v.backPrincipalPoint());
        s.set(ValueLayout.JAVA_DOUBLE, 40, v.frontNodalPoint());
        s.set(ValueLayout.JAVA_DOUBLE, 48, v.backNodalPoint());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.CardinalPoints[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 56L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 56 + 0, v[i].power());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 56 + 8, v[i].frontFocalPoint());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 56 + 16, v[i].backFocalPoint());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 56 + 24, v[i].frontPrincipalPoint());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 56 + 32, v[i].backPrincipalPoint());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 56 + 40, v[i].frontNodalPoint());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 56 + 48, v[i].backNodalPoint());
        }
        return s;
    }

    static Paraxial.CardinalPoints unpackCardinalPoints(MemorySegment s) {
        return new Paraxial.CardinalPoints(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8),
            s.get(ValueLayout.JAVA_DOUBLE, 16),
            s.get(ValueLayout.JAVA_DOUBLE, 24),
            s.get(ValueLayout.JAVA_DOUBLE, 32),
            s.get(ValueLayout.JAVA_DOUBLE, 40),
            s.get(ValueLayout.JAVA_DOUBLE, 48));
    }

    static MemorySegment pack(Arena arena, Paraxial.CardinalPointsF32 v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(28, 8);
        s.set(ValueLayout.JAVA_FLOAT, 0, v.power());
        s.set(ValueLayout.JAVA_FLOAT, 4, v.frontFocalPoint());
        s.set(ValueLayout.JAVA_FLOAT, 8, v.backFocalPoint());
        s.set(ValueLayout.JAVA_FLOAT, 12, v.frontPrincipalPoint());
        s.set(ValueLayout.JAVA_FLOAT, 16, v.backPrincipalPoint());
        s.set(ValueLayout.JAVA_FLOAT, 20, v.frontNodalPoint());
        s.set(ValueLayout.JAVA_FLOAT, 24, v.backNodalPoint());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.CardinalPointsF32[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 28L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 28 + 0, v[i].power());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 28 + 4, v[i].frontFocalPoint());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 28 + 8, v[i].backFocalPoint());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 28 + 12, v[i].frontPrincipalPoint());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 28 + 16, v[i].backPrincipalPoint());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 28 + 20, v[i].frontNodalPoint());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 28 + 24, v[i].backNodalPoint());
        }
        return s;
    }

    static Paraxial.CardinalPointsF32 unpackCardinalPointsF32(MemorySegment s) {
        return new Paraxial.CardinalPointsF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4),
            s.get(ValueLayout.JAVA_FLOAT, 8),
            s.get(ValueLayout.JAVA_FLOAT, 12),
            s.get(ValueLayout.JAVA_FLOAT, 16),
            s.get(ValueLayout.JAVA_FLOAT, 20),
            s.get(ValueLayout.JAVA_FLOAT, 24));
    }

    static MemorySegment pack(Arena arena, Paraxial.Complex v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(16, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, v.re());
        s.set(ValueLayout.JAVA_DOUBLE, 8, v.im());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.Complex[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 16L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 16 + 0, v[i].re());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 16 + 8, v[i].im());
        }
        return s;
    }

    static Paraxial.Complex unpackComplex(MemorySegment s) {
        return new Paraxial.Complex(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8));
    }

    static MemorySegment pack(Arena arena, Paraxial.ComplexF32 v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(8, 8);
        s.set(ValueLayout.JAVA_FLOAT, 0, v.re());
        s.set(ValueLayout.JAVA_FLOAT, 4, v.im());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.ComplexF32[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 8L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 8 + 0, v[i].re());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 8 + 4, v[i].im());
        }
        return s;
    }

    static Paraxial.ComplexF32 unpackComplexF32(MemorySegment s) {
        return new Paraxial.ComplexF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4));
    }

    static MemorySegment pack(Arena arena, Paraxial.Image v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(16, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, v.distance());
        s.set(ValueLayout.JAVA_DOUBLE, 8, v.magnification());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.Image[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 16L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 16 + 0, v[i].distance());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 16 + 8, v[i].magnification());
        }
        return s;
    }

    static Paraxial.Image unpackImage(MemorySegment s) {
        return new Paraxial.Image(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8));
    }

    static MemorySegment pack(Arena arena, Paraxial.ImageF32 v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(8, 8);
        s.set(ValueLayout.JAVA_FLOAT, 0, v.distance());
        s.set(ValueLayout.JAVA_FLOAT, 4, v.magnification());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.ImageF32[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 8L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 8 + 0, v[i].distance());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 8 + 4, v[i].magnification());
        }
        return s;
    }

    static Paraxial.ImageF32 unpackImageF32(MemorySegment s) {
        return new Paraxial.ImageF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4));
    }

    static Paraxial.MirrorSpotRadii unpackMirrorSpotRadii(MemorySegment s) {
        return new Paraxial.MirrorSpotRadii(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8));
    }

    static Paraxial.MirrorSpotRadiiF32 unpackMirrorSpotRadiiF32(MemorySegment s) {
        return new Paraxial.MirrorSpotRadiiF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4));
    }

    static Paraxial.ModeMatchingDistances unpackModeMatchingDistances(MemorySegment s) {
        return new Paraxial.ModeMatchingDistances(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8));
    }

    static Paraxial.ModeMatchingDistancesF32 unpackModeMatchingDistancesF32(MemorySegment s) {
        return new Paraxial.ModeMatchingDistancesF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4));
    }

    static MemorySegment pack(Arena arena, Paraxial.Ray v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(16, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, v.height());
        s.set(ValueLayout.JAVA_DOUBLE, 8, v.slope());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.Ray[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 16L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 16 + 0, v[i].height());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 16 + 8, v[i].slope());
        }
        return s;
    }

    static Paraxial.Ray unpackRay(MemorySegment s) {
        return new Paraxial.Ray(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8));
    }

    static MemorySegment pack(Arena arena, Paraxial.RayF32 v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(8, 8);
        s.set(ValueLayout.JAVA_FLOAT, 0, v.height());
        s.set(ValueLayout.JAVA_FLOAT, 4, v.slope());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.RayF32[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 8L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 8 + 0, v[i].height());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 8 + 4, v[i].slope());
        }
        return s;
    }

    static Paraxial.RayF32 unpackRayF32(MemorySegment s) {
        return new Paraxial.RayF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4));
    }

    static MemorySegment pack(Arena arena, Paraxial.RayMatrix v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(32, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, v.a());
        s.set(ValueLayout.JAVA_DOUBLE, 8, v.b());
        s.set(ValueLayout.JAVA_DOUBLE, 16, v.c());
        s.set(ValueLayout.JAVA_DOUBLE, 24, v.d());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.RayMatrix[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 32L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 32 + 0, v[i].a());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 32 + 8, v[i].b());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 32 + 16, v[i].c());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 32 + 24, v[i].d());
        }
        return s;
    }

    static Paraxial.RayMatrix unpackRayMatrix(MemorySegment s) {
        return new Paraxial.RayMatrix(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8),
            s.get(ValueLayout.JAVA_DOUBLE, 16),
            s.get(ValueLayout.JAVA_DOUBLE, 24));
    }

    static MemorySegment pack(Arena arena, Paraxial.RayMatrixF32 v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(16, 8);
        s.set(ValueLayout.JAVA_FLOAT, 0, v.a());
        s.set(ValueLayout.JAVA_FLOAT, 4, v.b());
        s.set(ValueLayout.JAVA_FLOAT, 8, v.c());
        s.set(ValueLayout.JAVA_FLOAT, 12, v.d());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.RayMatrixF32[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 16L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 16 + 0, v[i].a());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 16 + 4, v[i].b());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 16 + 8, v[i].c());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 16 + 12, v[i].d());
        }
        return s;
    }

    static Paraxial.RayMatrixF32 unpackRayMatrixF32(MemorySegment s) {
        return new Paraxial.RayMatrixF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4),
            s.get(ValueLayout.JAVA_FLOAT, 8),
            s.get(ValueLayout.JAVA_FLOAT, 12));
    }

    static MemorySegment pack(Arena arena, Paraxial.SeidelSums v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(40, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, v.spherical());
        s.set(ValueLayout.JAVA_DOUBLE, 8, v.coma());
        s.set(ValueLayout.JAVA_DOUBLE, 16, v.astigmatism());
        s.set(ValueLayout.JAVA_DOUBLE, 24, v.petzval());
        s.set(ValueLayout.JAVA_DOUBLE, 32, v.distortion());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.SeidelSums[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 40L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 40 + 0, v[i].spherical());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 40 + 8, v[i].coma());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 40 + 16, v[i].astigmatism());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 40 + 24, v[i].petzval());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 40 + 32, v[i].distortion());
        }
        return s;
    }

    static Paraxial.SeidelSums unpackSeidelSums(MemorySegment s) {
        return new Paraxial.SeidelSums(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8),
            s.get(ValueLayout.JAVA_DOUBLE, 16),
            s.get(ValueLayout.JAVA_DOUBLE, 24),
            s.get(ValueLayout.JAVA_DOUBLE, 32));
    }

    static MemorySegment pack(Arena arena, Paraxial.SeidelSumsF32 v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(20, 8);
        s.set(ValueLayout.JAVA_FLOAT, 0, v.spherical());
        s.set(ValueLayout.JAVA_FLOAT, 4, v.coma());
        s.set(ValueLayout.JAVA_FLOAT, 8, v.astigmatism());
        s.set(ValueLayout.JAVA_FLOAT, 12, v.petzval());
        s.set(ValueLayout.JAVA_FLOAT, 16, v.distortion());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.SeidelSumsF32[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 20L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 20 + 0, v[i].spherical());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 20 + 4, v[i].coma());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 20 + 8, v[i].astigmatism());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 20 + 12, v[i].petzval());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 20 + 16, v[i].distortion());
        }
        return s;
    }

    static Paraxial.SeidelSumsF32 unpackSeidelSumsF32(MemorySegment s) {
        return new Paraxial.SeidelSumsF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4),
            s.get(ValueLayout.JAVA_FLOAT, 8),
            s.get(ValueLayout.JAVA_FLOAT, 12),
            s.get(ValueLayout.JAVA_FLOAT, 16));
    }

    static MemorySegment pack(Arena arena, Paraxial.Waist v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(16, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, v.radius());
        s.set(ValueLayout.JAVA_DOUBLE, 8, v.position());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.Waist[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 16L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 16 + 0, v[i].radius());
            s.set(ValueLayout.JAVA_DOUBLE, (long) i * 16 + 8, v[i].position());
        }
        return s;
    }

    static Paraxial.Waist unpackWaist(MemorySegment s) {
        return new Paraxial.Waist(
            s.get(ValueLayout.JAVA_DOUBLE, 0),
            s.get(ValueLayout.JAVA_DOUBLE, 8));
    }

    static MemorySegment pack(Arena arena, Paraxial.WaistF32 v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(8, 8);
        s.set(ValueLayout.JAVA_FLOAT, 0, v.radius());
        s.set(ValueLayout.JAVA_FLOAT, 4, v.position());
        return s;
    }

    static MemorySegment pack(Arena arena, Paraxial.WaistF32[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 8L * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 8 + 0, v[i].radius());
            s.set(ValueLayout.JAVA_FLOAT, (long) i * 8 + 4, v[i].position());
        }
        return s;
    }

    static Paraxial.WaistF32 unpackWaistF32(MemorySegment s) {
        return new Paraxial.WaistF32(
            s.get(ValueLayout.JAVA_FLOAT, 0),
            s.get(ValueLayout.JAVA_FLOAT, 4));
    }

}
