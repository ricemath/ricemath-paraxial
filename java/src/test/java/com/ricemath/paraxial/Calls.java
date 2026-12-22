package com.ricemath.paraxial;

import java.util.Arrays;
import java.util.List;
import java.util.Map;

/** Calls each function of the library with a flat array of numbers (generated from the C header). */
final class Calls {
    private Calls() {
    }

    /** The function names. */
    static final List<String> NAMES = List.of("propagation", "thin_lens", "curved_mirror", "curved_interface", "compose", "trace_ray", "determinant", "rayleigh_range", "beam_radius", "wavefront_curvature", "gouy_phase", "divergence_half_angle", "waist_from_beam", "transform_q", "waist_after_system", "g_parameter", "cavity_waist", "gouy_phase_one_pass", "thick_lens_matrix", "thick_lens_focal_length", "thin_lens_image", "cardinal_points", "surface_seidel", "grin_medium", "real_refract", "real_transfer", "abbe_number", "partial_dispersion", "axial_colour", "secondary_spectrum", "stop_shift_seidel", "thin_lens_seidel", "best_form_shape", "mode_overlap", "system_image", "matrix_from_cardinal", "round_trip_stability", "round_trip_q", "round_trip_gouy", "rayleigh_range_m2", "divergence_half_angle_m2", "gouy_phase_hermite_gauss", "gouy_phase_laguerre_gauss", "matrix_power", "mirror_spot_radii", "mode_matching_distances", "achromat_powers", "system_seidel", "system_matrix");
    /** The result field names of each function. */
    static final Map<String, List<String>> FIELDS = Map.ofEntries(Map.entry("propagation", List.of("a", "b", "c", "d")),
        Map.entry("thin_lens", List.of("a", "b", "c", "d")),
        Map.entry("curved_mirror", List.of("a", "b", "c", "d")),
        Map.entry("curved_interface", List.of("a", "b", "c", "d")),
        Map.entry("compose", List.of("a", "b", "c", "d")),
        Map.entry("trace_ray", List.of("height", "slope")),
        Map.entry("determinant", List.of("-")),
        Map.entry("rayleigh_range", List.of("-")),
        Map.entry("beam_radius", List.of("-")),
        Map.entry("wavefront_curvature", List.of("-")),
        Map.entry("gouy_phase", List.of("-")),
        Map.entry("divergence_half_angle", List.of("-")),
        Map.entry("waist_from_beam", List.of("radius", "position")),
        Map.entry("transform_q", List.of("re", "im")),
        Map.entry("waist_after_system", List.of("radius", "position")),
        Map.entry("g_parameter", List.of("-")),
        Map.entry("cavity_waist", List.of("radius", "position")),
        Map.entry("gouy_phase_one_pass", List.of("-")),
        Map.entry("thick_lens_matrix", List.of("a", "b", "c", "d")),
        Map.entry("thick_lens_focal_length", List.of("-")),
        Map.entry("thin_lens_image", List.of("distance", "magnification")),
        Map.entry("cardinal_points", List.of("power", "front_focal_point", "back_focal_point", "front_principal_point", "back_principal_point", "front_nodal_point", "back_nodal_point")),
        Map.entry("surface_seidel", List.of("spherical", "coma", "astigmatism", "petzval", "distortion")),
        Map.entry("grin_medium", List.of("a", "b", "c", "d")),
        Map.entry("real_refract", List.of("height", "slope")),
        Map.entry("real_transfer", List.of("height", "slope")),
        Map.entry("abbe_number", List.of("-")),
        Map.entry("partial_dispersion", List.of("-")),
        Map.entry("axial_colour", List.of("-")),
        Map.entry("secondary_spectrum", List.of("-")),
        Map.entry("stop_shift_seidel", List.of("spherical", "coma", "astigmatism", "petzval", "distortion")),
        Map.entry("thin_lens_seidel", List.of("spherical", "coma", "astigmatism", "petzval", "distortion")),
        Map.entry("best_form_shape", List.of("-")),
        Map.entry("mode_overlap", List.of("-")),
        Map.entry("system_image", List.of("distance", "magnification")),
        Map.entry("matrix_from_cardinal", List.of("a", "b", "c", "d")),
        Map.entry("round_trip_stability", List.of("-")),
        Map.entry("round_trip_q", List.of("re", "im")),
        Map.entry("round_trip_gouy", List.of("-")),
        Map.entry("rayleigh_range_m2", List.of("-")),
        Map.entry("divergence_half_angle_m2", List.of("-")),
        Map.entry("gouy_phase_hermite_gauss", List.of("-")),
        Map.entry("gouy_phase_laguerre_gauss", List.of("-")),
        Map.entry("matrix_power", List.of("a", "b", "c", "d")),
        Map.entry("mirror_spot_radii", List.of("mirror_1", "mirror_2")),
        Map.entry("mode_matching_distances", List.of("distance_in", "distance_out")),
        Map.entry("achromat_powers", List.of("power_1", "power_2")),
        Map.entry("system_seidel", List.of("spherical", "coma", "astigmatism", "petzval", "distortion")),
        Map.entry("system_matrix", List.of("a", "b", "c", "d")));
    /** Sample input numbers of each function. */
    static final Map<String, double[]> SAMPLES = Map.ofEntries(Map.entry("propagation", new double[] {0.5}),
        Map.entry("thin_lens", new double[] {0.5}),
        Map.entry("curved_mirror", new double[] {0.2}),
        Map.entry("curved_interface", new double[] {0.2, 1.5, 1.5}),
        Map.entry("compose", new double[] {1.0, 0.5, -2.0, 0.0, 1.0, 0.5, -2.0, 0.0}),
        Map.entry("trace_ray", new double[] {1.0, 0.5, -2.0, 0.0, 0.1, 0.01}),
        Map.entry("determinant", new double[] {1.0, 0.5, -2.0, 0.0}),
        Map.entry("rayleigh_range", new double[] {0.5, 0.001, 1.5}),
        Map.entry("beam_radius", new double[] {0.5, 0.5, 0.5}),
        Map.entry("wavefront_curvature", new double[] {0.5, 0.5}),
        Map.entry("gouy_phase", new double[] {0.5, 0.5}),
        Map.entry("divergence_half_angle", new double[] {0.5, 0.001, 1.5}),
        Map.entry("waist_from_beam", new double[] {0.5, 0.2, 0.001, 1.5}),
        Map.entry("transform_q", new double[] {1.0, 0.5, -2.0, 0.0, 0.2, 0.5}),
        Map.entry("waist_after_system", new double[] {1.0, 0.5, -2.0, 0.0, 0.001, 0.2, 0.001, 1.5, 1.5}),
        Map.entry("g_parameter", new double[] {0.5, 0.2}),
        Map.entry("cavity_waist", new double[] {0.5, 0.2, -0.2, 0.001}),
        Map.entry("gouy_phase_one_pass", new double[] {0.5, 0.2, -0.2}),
        Map.entry("thick_lens_matrix", new double[] {0.2, -0.2, 0.5, 1.5, 1.5}),
        Map.entry("thick_lens_focal_length", new double[] {0.2, -0.2, 0.5, 1.5, 1.5}),
        Map.entry("thin_lens_image", new double[] {0.5, 0.8}),
        Map.entry("cardinal_points", new double[] {1.0, 0.5, -2.0, 0.0, 1.5, 1.5}),
        Map.entry("surface_seidel", new double[] {0.2, 1.5, 1.5, 0.1, 0.01, 0.1, 0.01}),
        Map.entry("grin_medium", new double[] {0.5, 0.5}),
        Map.entry("real_refract", new double[] {0.2, 1.5, 1.5, 0.1, 0.01}),
        Map.entry("real_transfer", new double[] {0.5, 0.1, 0.01}),
        Map.entry("abbe_number", new double[] {1.52, 1.53, 1.51}),
        Map.entry("partial_dispersion", new double[] {1.5, 1.5, 1.53, 1.51}),
        Map.entry("axial_colour", new double[] {0.5, 50.0}),
        Map.entry("secondary_spectrum", new double[] {0.5, 0.5, 40.0, 0.5, 60.0}),
        Map.entry("stop_shift_seidel", new double[] {0.1, 0.2, 0.3, 0.4, 0.5, 0.5}),
        Map.entry("thin_lens_seidel", new double[] {0.5, 1.5, 0.5, 0.5, 0.5, 0.5}),
        Map.entry("best_form_shape", new double[] {1.5, 0.5}),
        Map.entry("mode_overlap", new double[] {0.2, 0.5, 0.2, 0.5}),
        Map.entry("system_image", new double[] {1.0, 0.5, -2.0, 0.0, 0.8}),
        Map.entry("matrix_from_cardinal", new double[] {0.5, 0.5, 0.5, 1.5, 1.5}),
        Map.entry("round_trip_stability", new double[] {1.0, 0.5, -2.0, 0.0}),
        Map.entry("round_trip_q", new double[] {1.0, 0.5, -2.0, 0.0}),
        Map.entry("round_trip_gouy", new double[] {1.0, 0.5, -2.0, 0.0}),
        Map.entry("rayleigh_range_m2", new double[] {0.5, 0.001, 1.5, 1.5}),
        Map.entry("divergence_half_angle_m2", new double[] {0.5, 0.001, 1.5, 1.5}),
        Map.entry("gouy_phase_hermite_gauss", new double[] {0.5, 0.5, 2.0, 2.0}),
        Map.entry("gouy_phase_laguerre_gauss", new double[] {0.5, 0.5, 2.0, 2.0}),
        Map.entry("matrix_power", new double[] {1.0, 0.5, -2.0, 0.0, 2.0}),
        Map.entry("mirror_spot_radii", new double[] {0.5, 0.2, -0.2, 0.001}),
        Map.entry("mode_matching_distances", new double[] {0.5, 0.5, 0.5, 0.001, 1.5}),
        Map.entry("achromat_powers", new double[] {0.5, 40.0, 60.0}),
        Map.entry("system_seidel", new double[] {0.02, -0.03, 1.0, 1.5, 1.0, 0.4, 1.0, 0.0, 0.1, 0.05}),
        Map.entry("system_matrix", new double[] {1.0, 0.5, -2.0, 0.0, 1.0, 0.5, -2.0, 0.0}));

    /**
     * Calls one function. The layout of {@code a}: the arguments in order; a record spread out; a slice as its elements.
     * For systemSeidel: curvatures, indices, gaps, marginal ray, chief ray.
     */
    static double[] call(String name, double[] a, boolean f32) {
        switch (name) {
        case "propagation": {
            if (!f32) {
                var r = Paraxial.propagation(a[0]);
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            var r = Paraxial.propagation((float) a[0]);
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        case "thin_lens": {
            if (!f32) {
                var r = Paraxial.thinLens(a[0]);
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            var r = Paraxial.thinLens((float) a[0]);
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        case "curved_mirror": {
            if (!f32) {
                var r = Paraxial.curvedMirror(a[0]);
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            var r = Paraxial.curvedMirror((float) a[0]);
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        case "curved_interface": {
            if (!f32) {
                var r = Paraxial.curvedInterface(a[0], a[1], a[2]);
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            var r = Paraxial.curvedInterface((float) a[0], (float) a[1], (float) a[2]);
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        case "compose": {
            if (!f32) {
                var r = Paraxial.compose(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]), new Paraxial.RayMatrix(a[4], a[5], a[6], a[7]));
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            var r = Paraxial.compose(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]), new Paraxial.RayMatrixF32((float) a[4], (float) a[5], (float) a[6], (float) a[7]));
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        case "trace_ray": {
            if (!f32) {
                var r = Paraxial.traceRay(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]), new Paraxial.Ray(a[4], a[5]));
                return new double[] {r.height(), r.slope()};
            }
            var r = Paraxial.traceRay(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]), new Paraxial.RayF32((float) a[4], (float) a[5]));
            return new double[] {r.height(), r.slope()};
        }
        case "determinant": {
            if (!f32) {
                var r = Paraxial.determinant(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]));
                return new double[] {r};
            }
            var r = Paraxial.determinant(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]));
            return new double[] {r};
        }
        case "rayleigh_range": {
            if (!f32) {
                var r = Paraxial.rayleighRange(a[0], a[1], a[2]);
                return new double[] {r};
            }
            var r = Paraxial.rayleighRange((float) a[0], (float) a[1], (float) a[2]);
            return new double[] {r};
        }
        case "beam_radius": {
            if (!f32) {
                var r = Paraxial.beamRadius(a[0], a[1], a[2]);
                return new double[] {r};
            }
            var r = Paraxial.beamRadius((float) a[0], (float) a[1], (float) a[2]);
            return new double[] {r};
        }
        case "wavefront_curvature": {
            if (!f32) {
                var r = Paraxial.wavefrontCurvature(a[0], a[1]);
                return new double[] {r};
            }
            var r = Paraxial.wavefrontCurvature((float) a[0], (float) a[1]);
            return new double[] {r};
        }
        case "gouy_phase": {
            if (!f32) {
                var r = Paraxial.gouyPhase(a[0], a[1]);
                return new double[] {r};
            }
            var r = Paraxial.gouyPhase((float) a[0], (float) a[1]);
            return new double[] {r};
        }
        case "divergence_half_angle": {
            if (!f32) {
                var r = Paraxial.divergenceHalfAngle(a[0], a[1], a[2]);
                return new double[] {r};
            }
            var r = Paraxial.divergenceHalfAngle((float) a[0], (float) a[1], (float) a[2]);
            return new double[] {r};
        }
        case "waist_from_beam": {
            if (!f32) {
                var r = Paraxial.waistFromBeam(a[0], a[1], a[2], a[3]);
                return new double[] {r.radius(), r.position()};
            }
            var r = Paraxial.waistFromBeam((float) a[0], (float) a[1], (float) a[2], (float) a[3]);
            return new double[] {r.radius(), r.position()};
        }
        case "transform_q": {
            if (!f32) {
                var r = Paraxial.transformQ(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]), new Paraxial.Complex(a[4], a[5]));
                return new double[] {r.re(), r.im()};
            }
            var r = Paraxial.transformQ(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]), new Paraxial.ComplexF32((float) a[4], (float) a[5]));
            return new double[] {r.re(), r.im()};
        }
        case "waist_after_system": {
            if (!f32) {
                var r = Paraxial.waistAfterSystem(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]), new Paraxial.Waist(a[4], a[5]), a[6], a[7], a[8]);
                return new double[] {r.radius(), r.position()};
            }
            var r = Paraxial.waistAfterSystem(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]), new Paraxial.WaistF32((float) a[4], (float) a[5]), (float) a[6], (float) a[7], (float) a[8]);
            return new double[] {r.radius(), r.position()};
        }
        case "g_parameter": {
            if (!f32) {
                var r = Paraxial.gParameter(a[0], a[1]);
                return new double[] {r};
            }
            var r = Paraxial.gParameter((float) a[0], (float) a[1]);
            return new double[] {r};
        }
        case "cavity_waist": {
            if (!f32) {
                var r = Paraxial.cavityWaist(a[0], a[1], a[2], a[3]);
                return new double[] {r.radius(), r.position()};
            }
            var r = Paraxial.cavityWaist((float) a[0], (float) a[1], (float) a[2], (float) a[3]);
            return new double[] {r.radius(), r.position()};
        }
        case "gouy_phase_one_pass": {
            if (!f32) {
                var r = Paraxial.gouyPhaseOnePass(a[0], a[1], a[2]);
                return new double[] {r};
            }
            var r = Paraxial.gouyPhaseOnePass((float) a[0], (float) a[1], (float) a[2]);
            return new double[] {r};
        }
        case "thick_lens_matrix": {
            if (!f32) {
                var r = Paraxial.thickLensMatrix(a[0], a[1], a[2], a[3], a[4]);
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            var r = Paraxial.thickLensMatrix((float) a[0], (float) a[1], (float) a[2], (float) a[3], (float) a[4]);
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        case "thick_lens_focal_length": {
            if (!f32) {
                var r = Paraxial.thickLensFocalLength(a[0], a[1], a[2], a[3], a[4]);
                return new double[] {r};
            }
            var r = Paraxial.thickLensFocalLength((float) a[0], (float) a[1], (float) a[2], (float) a[3], (float) a[4]);
            return new double[] {r};
        }
        case "thin_lens_image": {
            if (!f32) {
                var r = Paraxial.thinLensImage(a[0], a[1]);
                return new double[] {r.distance(), r.magnification()};
            }
            var r = Paraxial.thinLensImage((float) a[0], (float) a[1]);
            return new double[] {r.distance(), r.magnification()};
        }
        case "cardinal_points": {
            if (!f32) {
                var r = Paraxial.cardinalPoints(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]), a[4], a[5]);
                return new double[] {r.power(), r.frontFocalPoint(), r.backFocalPoint(), r.frontPrincipalPoint(), r.backPrincipalPoint(), r.frontNodalPoint(), r.backNodalPoint()};
            }
            var r = Paraxial.cardinalPoints(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]), (float) a[4], (float) a[5]);
            return new double[] {r.power(), r.frontFocalPoint(), r.backFocalPoint(), r.frontPrincipalPoint(), r.backPrincipalPoint(), r.frontNodalPoint(), r.backNodalPoint()};
        }
        case "surface_seidel": {
            if (!f32) {
                var r = Paraxial.surfaceSeidel(a[0], a[1], a[2], new Paraxial.Ray(a[3], a[4]), new Paraxial.Ray(a[5], a[6]));
                return new double[] {r.spherical(), r.coma(), r.astigmatism(), r.petzval(), r.distortion()};
            }
            var r = Paraxial.surfaceSeidel((float) a[0], (float) a[1], (float) a[2], new Paraxial.RayF32((float) a[3], (float) a[4]), new Paraxial.RayF32((float) a[5], (float) a[6]));
            return new double[] {r.spherical(), r.coma(), r.astigmatism(), r.petzval(), r.distortion()};
        }
        case "grin_medium": {
            if (!f32) {
                var r = Paraxial.grinMedium(a[0], a[1]);
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            var r = Paraxial.grinMedium((float) a[0], (float) a[1]);
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        case "real_refract": {
            if (!f32) {
                var r = Paraxial.realRefract(a[0], a[1], a[2], new Paraxial.Ray(a[3], a[4]));
                return new double[] {r.height(), r.slope()};
            }
            var r = Paraxial.realRefract((float) a[0], (float) a[1], (float) a[2], new Paraxial.RayF32((float) a[3], (float) a[4]));
            return new double[] {r.height(), r.slope()};
        }
        case "real_transfer": {
            if (!f32) {
                var r = Paraxial.realTransfer(a[0], new Paraxial.Ray(a[1], a[2]));
                return new double[] {r.height(), r.slope()};
            }
            var r = Paraxial.realTransfer((float) a[0], new Paraxial.RayF32((float) a[1], (float) a[2]));
            return new double[] {r.height(), r.slope()};
        }
        case "abbe_number": {
            if (!f32) {
                var r = Paraxial.abbeNumber(a[0], a[1], a[2]);
                return new double[] {r};
            }
            var r = Paraxial.abbeNumber((float) a[0], (float) a[1], (float) a[2]);
            return new double[] {r};
        }
        case "partial_dispersion": {
            if (!f32) {
                var r = Paraxial.partialDispersion(a[0], a[1], a[2], a[3]);
                return new double[] {r};
            }
            var r = Paraxial.partialDispersion((float) a[0], (float) a[1], (float) a[2], (float) a[3]);
            return new double[] {r};
        }
        case "axial_colour": {
            if (!f32) {
                var r = Paraxial.axialColour(a[0], a[1]);
                return new double[] {r};
            }
            var r = Paraxial.axialColour((float) a[0], (float) a[1]);
            return new double[] {r};
        }
        case "secondary_spectrum": {
            if (!f32) {
                var r = Paraxial.secondarySpectrum(a[0], a[1], a[2], a[3], a[4]);
                return new double[] {r};
            }
            var r = Paraxial.secondarySpectrum((float) a[0], (float) a[1], (float) a[2], (float) a[3], (float) a[4]);
            return new double[] {r};
        }
        case "stop_shift_seidel": {
            if (!f32) {
                var r = Paraxial.stopShiftSeidel(new Paraxial.SeidelSums(a[0], a[1], a[2], a[3], a[4]), a[5]);
                return new double[] {r.spherical(), r.coma(), r.astigmatism(), r.petzval(), r.distortion()};
            }
            var r = Paraxial.stopShiftSeidel(new Paraxial.SeidelSumsF32((float) a[0], (float) a[1], (float) a[2], (float) a[3], (float) a[4]), (float) a[5]);
            return new double[] {r.spherical(), r.coma(), r.astigmatism(), r.petzval(), r.distortion()};
        }
        case "thin_lens_seidel": {
            if (!f32) {
                var r = Paraxial.thinLensSeidel(a[0], a[1], a[2], a[3], a[4], a[5]);
                return new double[] {r.spherical(), r.coma(), r.astigmatism(), r.petzval(), r.distortion()};
            }
            var r = Paraxial.thinLensSeidel((float) a[0], (float) a[1], (float) a[2], (float) a[3], (float) a[4], (float) a[5]);
            return new double[] {r.spherical(), r.coma(), r.astigmatism(), r.petzval(), r.distortion()};
        }
        case "best_form_shape": {
            if (!f32) {
                var r = Paraxial.bestFormShape(a[0], a[1]);
                return new double[] {r};
            }
            var r = Paraxial.bestFormShape((float) a[0], (float) a[1]);
            return new double[] {r};
        }
        case "mode_overlap": {
            if (!f32) {
                var r = Paraxial.modeOverlap(new Paraxial.Complex(a[0], a[1]), new Paraxial.Complex(a[2], a[3]));
                return new double[] {r};
            }
            var r = Paraxial.modeOverlap(new Paraxial.ComplexF32((float) a[0], (float) a[1]), new Paraxial.ComplexF32((float) a[2], (float) a[3]));
            return new double[] {r};
        }
        case "system_image": {
            if (!f32) {
                var r = Paraxial.systemImage(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]), a[4]);
                return new double[] {r.distance(), r.magnification()};
            }
            var r = Paraxial.systemImage(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]), (float) a[4]);
            return new double[] {r.distance(), r.magnification()};
        }
        case "matrix_from_cardinal": {
            if (!f32) {
                var r = Paraxial.matrixFromCardinal(a[0], a[1], a[2], a[3], a[4]);
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            var r = Paraxial.matrixFromCardinal((float) a[0], (float) a[1], (float) a[2], (float) a[3], (float) a[4]);
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        case "round_trip_stability": {
            if (!f32) {
                var r = Paraxial.roundTripStability(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]));
                return new double[] {r};
            }
            var r = Paraxial.roundTripStability(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]));
            return new double[] {r};
        }
        case "round_trip_q": {
            if (!f32) {
                var r = Paraxial.roundTripQ(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]));
                return new double[] {r.re(), r.im()};
            }
            var r = Paraxial.roundTripQ(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]));
            return new double[] {r.re(), r.im()};
        }
        case "round_trip_gouy": {
            if (!f32) {
                var r = Paraxial.roundTripGouy(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]));
                return new double[] {r};
            }
            var r = Paraxial.roundTripGouy(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]));
            return new double[] {r};
        }
        case "rayleigh_range_m2": {
            if (!f32) {
                var r = Paraxial.rayleighRangeM2(a[0], a[1], a[2], a[3]);
                return new double[] {r};
            }
            var r = Paraxial.rayleighRangeM2((float) a[0], (float) a[1], (float) a[2], (float) a[3]);
            return new double[] {r};
        }
        case "divergence_half_angle_m2": {
            if (!f32) {
                var r = Paraxial.divergenceHalfAngleM2(a[0], a[1], a[2], a[3]);
                return new double[] {r};
            }
            var r = Paraxial.divergenceHalfAngleM2((float) a[0], (float) a[1], (float) a[2], (float) a[3]);
            return new double[] {r};
        }
        case "gouy_phase_hermite_gauss": {
            if (!f32) {
                var r = Paraxial.gouyPhaseHermiteGauss(a[0], a[1], (int) a[2], (int) a[3]);
                return new double[] {r};
            }
            var r = Paraxial.gouyPhaseHermiteGauss((float) a[0], (float) a[1], (int) a[2], (int) a[3]);
            return new double[] {r};
        }
        case "gouy_phase_laguerre_gauss": {
            if (!f32) {
                var r = Paraxial.gouyPhaseLaguerreGauss(a[0], a[1], (int) a[2], (int) a[3]);
                return new double[] {r};
            }
            var r = Paraxial.gouyPhaseLaguerreGauss((float) a[0], (float) a[1], (int) a[2], (int) a[3]);
            return new double[] {r};
        }
        case "matrix_power": {
            if (!f32) {
                var r = Paraxial.matrixPower(new Paraxial.RayMatrix(a[0], a[1], a[2], a[3]), (int) a[4]);
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            var r = Paraxial.matrixPower(new Paraxial.RayMatrixF32((float) a[0], (float) a[1], (float) a[2], (float) a[3]), (int) a[4]);
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        case "mirror_spot_radii": {
            if (!f32) {
                var r = Paraxial.mirrorSpotRadii(a[0], a[1], a[2], a[3]);
                return new double[] {r.mirror1(), r.mirror2()};
            }
            var r = Paraxial.mirrorSpotRadii((float) a[0], (float) a[1], (float) a[2], (float) a[3]);
            return new double[] {r.mirror1(), r.mirror2()};
        }
        case "mode_matching_distances": {
            if (!f32) {
                var r = Paraxial.modeMatchingDistances(a[0], a[1], a[2], a[3], a[4]);
                return new double[] {r.distanceIn(), r.distanceOut()};
            }
            var r = Paraxial.modeMatchingDistances((float) a[0], (float) a[1], (float) a[2], (float) a[3], (float) a[4]);
            return new double[] {r.distanceIn(), r.distanceOut()};
        }
        case "achromat_powers": {
            if (!f32) {
                var r = Paraxial.achromatPowers(a[0], a[1], a[2]);
                return new double[] {r.power1(), r.power2()};
            }
            var r = Paraxial.achromatPowers((float) a[0], (float) a[1], (float) a[2]);
            return new double[] {r.power1(), r.power2()};
        }
        case "system_seidel": {
            if (!f32) {
                int n = (a.length - 4) / 3;
                double[] cs = new double[n]; double[] ix = new double[n + 1]; double[] gp = new double[n - 1];
                for (int k = 0; k < n; k++) { cs[k] = a[k]; }
                for (int k = 0; k <= n; k++) { ix[k] = a[n + k]; }
                for (int k = 0; k < n - 1; k++) { gp[k] = a[2 * n + 1 + k]; }
                var r = Paraxial.systemSeidel(cs, ix, gp, new Paraxial.Ray(a[a.length - 4], a[a.length - 3]), new Paraxial.Ray(a[a.length - 2], a[a.length - 1]));
                return new double[] {r.spherical(), r.coma(), r.astigmatism(), r.petzval(), r.distortion()};
            }
            int n = (a.length - 4) / 3;
            float[] cs = new float[n]; float[] ix = new float[n + 1]; float[] gp = new float[n - 1];
            for (int k = 0; k < n; k++) { cs[k] = (float) a[k]; }
            for (int k = 0; k <= n; k++) { ix[k] = (float) a[n + k]; }
            for (int k = 0; k < n - 1; k++) { gp[k] = (float) a[2 * n + 1 + k]; }
            var r = Paraxial.systemSeidel(cs, ix, gp, new Paraxial.RayF32((float) a[a.length - 4], (float) a[a.length - 3]), new Paraxial.RayF32((float) a[a.length - 2], (float) a[a.length - 1]));
            return new double[] {r.spherical(), r.coma(), r.astigmatism(), r.petzval(), r.distortion()};
        }
        case "system_matrix": {
            if (!f32) {
                Paraxial.RayMatrix[] els = new Paraxial.RayMatrix[(a.length - 0) / 4];
                for (int k = 0; k < els.length; k++) { int o = 0 + k * 4; els[k] = new Paraxial.RayMatrix(a[o + 0], a[o + 1], a[o + 2], a[o + 3]); }
                var r = Paraxial.systemMatrix(els);
                return new double[] {r.a(), r.b(), r.c(), r.d()};
            }
            Paraxial.RayMatrixF32[] els = new Paraxial.RayMatrixF32[(a.length - 0) / 4];
            for (int k = 0; k < els.length; k++) { int o = 0 + k * 4; els[k] = new Paraxial.RayMatrixF32((float) a[o + 0], (float) a[o + 1], (float) a[o + 2], (float) a[o + 3]); }
            var r = Paraxial.systemMatrix(els);
            return new double[] {r.a(), r.b(), r.c(), r.d()};
        }
        default:
            throw new IllegalArgumentException("no function " + name);
        }
    }
}
