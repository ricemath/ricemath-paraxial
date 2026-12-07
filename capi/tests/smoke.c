/* C99 checks of the generated declarations against the Rust static library. */
#include "ricemath_paraxial.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static unsigned checks = 0;
static int failed = 0;

static void check(int condition, const char *name)
{
    ++checks;
    if (!condition) {
        (void)printf("FAILED: %s\n", name);
        failed = 1;
    }
}

#define LAYOUT(TYPE, FIELD, COUNT, OFFSET, T) \
    check(sizeof(TYPE) == (COUNT) * sizeof(T), #TYPE " size"); \
    check(offsetof(TYPE, FIELD) == (OFFSET) * sizeof(T), #TYPE "." #FIELD)

#define PRECISION(S, T) do { \
    rm_paraxial_ray_matrix##S out = {17, 19, 23, 29}; \
    rm_paraxial_ray_matrix##S elements[65] = {{1, 0, 0, 1}}; \
    rm_paraxial_waist##S waist = {17, 19}; \
    T det = 0; \
    LAYOUT(rm_paraxial_ray_matrix##S, b, 4, 1, T); \
    check(offsetof(rm_paraxial_ray_matrix##S, c) == 2 * sizeof(T), "matrix c" #S); \
    check(offsetof(rm_paraxial_ray_matrix##S, d) == 3 * sizeof(T), "matrix d" #S); \
    LAYOUT(rm_paraxial_ray##S, slope, 2, 1, T); \
    LAYOUT(rm_paraxial_complex##S, im, 2, 1, T); \
    LAYOUT(rm_paraxial_waist##S, position, 2, 1, T); \
    LAYOUT(rm_paraxial_image##S, magnification, 2, 1, T); \
    LAYOUT(rm_paraxial_cardinal_points_result##S, back_nodal_point, 7, 6, T); \
    LAYOUT(rm_paraxial_seidel_sums##S, distortion, 5, 4, T); \
    check(rm_paraxial_thin_lens##S(0, &out, NULL) == 257, "lens error" #S); \
    check(out.a == 17 && out.b == 19 && out.c == 23 && out.d == 29, "marker" #S); \
    check(rm_paraxial_propagation##S(0, &out, NULL) == 0, "propagation" #S); \
    check(out.a == 1 && out.b == 0 && out.c == 0 && out.d == 1, "identity" #S); \
    check(rm_paraxial_determinant##S(&out, &det, NULL) == 0, "determinant" #S); \
    check(det == 1, "identity determinant" #S); \
    check(rm_paraxial_propagation##S((T)0.5, &elements[0], NULL) == 0, "first" #S); \
    check(rm_paraxial_thin_lens##S((T)0.5, &elements[1], NULL) == 0, "lens" #S); \
    check(elements[1].c == -2, "lens power" #S); \
    check(rm_paraxial_propagation##S((T)0.5, &elements[2], NULL) == 0, "last" #S); \
    check(rm_paraxial_system_matrix##S(elements, 3, &out, NULL) == 0, "system" #S); \
    check(out.a == 0 && out.b == (T)0.5 && out.c == -2 && out.d == 0, "Fourier" #S); \
    check(rm_paraxial_system_matrix##S(elements, 0, &out, NULL) == 0, "empty" #S); \
    check(out.a == 1 && out.b == 0 && out.c == 0 && out.d == 1, "empty identity" #S); \
    check(rm_paraxial_cavity_waist##S(2, 1, 1, (T)633e-9, &waist, NULL) == 2, \
          "concentric cavity" #S); \
    check(rm_paraxial_propagation##S(0, NULL, NULL) == 515, "null output" #S); \
    check(rm_paraxial_system_matrix##S(elements, 65, &out, NULL) == 513, "length" #S); \
    check(rm_paraxial_system_matrix##S(NULL, 0, &out, NULL) == 259, "null slice" #S); \
} while (0)


/* Given the public detail type, check its documented ABI without host conditions. */
static void detail_layout(void)
{
    check(sizeof(rm_paraxial_error_detail) == 208, "detail size");
#define DETAIL_OFFSET(F, N) \
    check(offsetof(rm_paraxial_error_detail, F) == (N), "detail offset " #F)
    DETAIL_OFFSET(code, 0);
    DETAIL_OFFSET(set, 4);
    DETAIL_OFFSET(expected, 8);
    DETAIL_OFFSET(found, 16);
    DETAIL_OFFSET(index, 24);
    DETAIL_OFFSET(expected_value, 32);
    DETAIL_OFFSET(found_value, 40);
    DETAIL_OFFSET(field, 48);
    DETAIL_OFFSET(reason, 80);
#undef DETAIL_OFFSET
    check(RM_PARAXIAL_DETAIL_EXPECTED == 1, "expected bit");
    check(RM_PARAXIAL_DETAIL_FOUND == 2, "found bit");
    check(RM_PARAXIAL_DETAIL_INDEX == 4, "index bit");
    check(RM_PARAXIAL_DETAIL_EXPECTED_VALUE == 8, "expected value bit");
    check(RM_PARAXIAL_DETAIL_FOUND_VALUE == 16, "found value bit");
}

/* The success contract covers every byte, including the floating representations. */
static int detail_is_zero(const rm_paraxial_error_detail *detail)
{
    rm_paraxial_error_detail zero;
    (void)memset(&zero, 0, sizeof zero);
    return memcmp((const unsigned char *)detail, (const unsigned char *)&zero, sizeof zero) == 0;
}

/* Given dirty details, errors populate them and a later success clears every byte. */
#define DETAIL_ERRORS(S, T) static void detail_errors##S(void) { \
    rm_paraxial_error_detail d; \
    rm_paraxial_ray_matrix##S out = {17, 19, 23, 29}; \
    rm_paraxial_ray_matrix##S elements[65] = {{1, 0, 0, 1}}; \
    rm_paraxial_waist##S w = {17, 19}; \
    (void)memset(&d, 0x5a, sizeof d); \
    check(rm_paraxial_thin_lens##S(0, &out, &d) == 257, "detail lens code" #S); \
    check(d.code == 257 && d.set == 0, "detail lens status" #S); \
    check(strcmp(d.field, "focal_length") == 0, "detail lens field" #S); \
    check(strcmp(d.reason, "must not be 0") == 0, "detail lens reason" #S); \
    check(out.a == 17 && out.b == 19 && out.c == 23 && out.d == 29, \
          "detail lens preserves output" #S); \
    check(rm_paraxial_propagation##S(0, &out, &d) == 0, "clear error code" #S); \
    check(detail_is_zero(&d), "clear earlier error" #S); \
    (void)memset(&d, 0x5a, sizeof d); \
    check(rm_paraxial_system_matrix##S(elements, 65, &out, &d) == 513, \
          "detail length code" #S); \
    check(d.code == 513 && strcmp(d.field, "elements_len") == 0, \
          "detail length field" #S); \
    check(d.set == 3 && d.expected == 64 && d.found == 65, "detail length numbers" #S); \
    (void)memset(&d, 0x5a, sizeof d); \
    check(rm_paraxial_cavity_waist##S(2, 1, 1, (T)633e-9, &w, &d) == 2, \
          "detail cavity code" #S); \
    check(d.code == 2 && d.field[0] == '\0' && d.set == 0, "detail cavity status" #S); \
    check(strcmp(d.reason, "the cavity is not stable") == 0, "detail cavity reason" #S); \
    (void)memset(&d, 0x5a, sizeof d); \
    check(rm_paraxial_propagation##S(0, NULL, &d) == 515, "detail null code" #S); \
    check(d.code == 515 && strcmp(d.field, "out") == 0 && d.set == 0, \
          "detail null field" #S); \
    check(strcmp(d.reason, "the pointer is null") == 0, "detail null reason" #S); \
    check(rm_paraxial_thin_lens##S(0, &out, NULL) == 257, "no detail lens" #S); \
    check(rm_paraxial_system_matrix##S(elements, 65, &out, NULL) == 513, \
          "no detail length" #S); \
    check(rm_paraxial_cavity_waist##S(2, 1, 1, (T)633e-9, &w, NULL) == 2, \
          "no detail cavity" #S); \
    check(rm_paraxial_propagation##S(0, NULL, NULL) == 515, "no detail null" #S); \
}

#define VALID_CALL(CALL, FINITE) { \
    (void)memset(&d, 0x5a, sizeof d); \
    check((CALL) == 0, #CALL " status"); \
    check((FINITE), #CALL " finite output"); \
    check(detail_is_zero(&d), #CALL " zero detail"); \
}
#define FINITE_W(W) (isfinite((W).radius) && isfinite((W).position))
#define FINITE_M(M) (isfinite((M).a) && isfinite((M).b) && isfinite((M).c) && isfinite((M).d))

/* When each part 2 function succeeds, all outputs are finite and details are zero. */
#define VALID_OPTICS(S, T) static void valid_optics##S(void) { \
    rm_paraxial_error_detail d; \
    rm_paraxial_ray_matrix##S propagation = {1, 1, 0, 1}; \
    rm_paraxial_ray_matrix##S lens = {1, 0, -2, 1}; \
    rm_paraxial_ray_matrix##S m; \
    rm_paraxial_complex##S q = {(T)0.5, 2}; \
    rm_paraxial_complex##S transformed; \
    rm_paraxial_waist##S waist = {(T)1e-3, -1}; \
    rm_paraxial_waist##S w; \
    rm_paraxial_image##S image; \
    rm_paraxial_cardinal_points_result##S points; \
    rm_paraxial_ray##S marginal = {(T)1e-3, 0}; \
    rm_paraxial_ray##S chief = {0, (T)0.01}; \
    rm_paraxial_seidel_sums##S sums; \
    T scalar = 0; \
    T second = 0; \
    VALID_CALL(rm_paraxial_rayleigh_range##S((T)1e-3, (T)633e-9, 1, &scalar, &d), isfinite(scalar)); \
    VALID_CALL(rm_paraxial_beam_radius##S((T)1e-3, (T)4.96, 1, &scalar, &d), isfinite(scalar)); \
    VALID_CALL(rm_paraxial_wavefront_curvature##S((T)4.96, 1, &scalar, &d), isfinite(scalar)); \
    VALID_CALL(rm_paraxial_gouy_phase##S((T)4.96, 1, &scalar, &d), isfinite(scalar)); \
    VALID_CALL(rm_paraxial_divergence_half_angle##S((T)1e-3, (T)633e-9, 1, &scalar, &d), isfinite(scalar)); \
    VALID_CALL(rm_paraxial_waist_from_beam##S((T)2e-3, (T)0.1, (T)633e-9, 1, &w, &d), FINITE_W(w)); \
    VALID_CALL(rm_paraxial_transform_q##S(&propagation, &q, &transformed, &d), \
               isfinite(transformed.re) && isfinite(transformed.im)); \
    VALID_CALL(rm_paraxial_waist_after_system##S(&lens, &waist, (T)633e-9, 1, 1, &w, &d), FINITE_W(w)); \
    VALID_CALL(rm_paraxial_g_parameter##S((T)0.5, 1, &scalar, &d), isfinite(scalar)); \
    VALID_CALL(rm_paraxial_cavity_waist##S((T)0.5, 1, 1, (T)633e-9, &w, &d), FINITE_W(w)); \
    VALID_CALL(rm_paraxial_mirror_spot_radii##S((T)0.5, 1, 1, (T)633e-9, &scalar, &second, &d), \
               isfinite(scalar) && isfinite(second)); \
    VALID_CALL(rm_paraxial_gouy_phase_one_pass##S((T)0.5, 1, 1, &scalar, &d), isfinite(scalar)); \
    VALID_CALL(rm_paraxial_thick_lens_matrix##S((T)0.02, (T)-0.02, (T)0.005, (T)1.5, 1, &m, &d), FINITE_M(m)); \
    VALID_CALL(rm_paraxial_thick_lens_focal_length##S((T)0.02, (T)-0.02, (T)0.005, (T)1.5, 1, &scalar, &d), \
               isfinite(scalar)); \
    VALID_CALL(rm_paraxial_thin_lens_image##S((T)0.1, (T)-0.3, &image, &d), \
               isfinite(image.distance) && isfinite(image.magnification)); \
    VALID_CALL(rm_paraxial_cardinal_points##S(&m, 1, 1, &points, &d), \
               isfinite(points.power) && isfinite(points.front_focal_point) && \
               isfinite(points.back_focal_point) && isfinite(points.front_principal_point) && \
               isfinite(points.back_principal_point) && isfinite(points.front_nodal_point) && \
               isfinite(points.back_nodal_point)); \
    VALID_CALL(rm_paraxial_surface_seidel##S((T)0.02, 1, (T)1.5, &marginal, &chief, &sums, &d), \
               isfinite(sums.spherical) && isfinite(sums.coma) && isfinite(sums.astigmatism) && \
               isfinite(sums.petzval) && isfinite(sums.distortion)); \
}

DETAIL_ERRORS(, double)
DETAIL_ERRORS(_f32, float)
VALID_OPTICS(, double)
VALID_OPTICS(_f32, float)

/* Given valid inputs or domain errors, exercise all added exports in both precisions. */
#define ADDED(S, T) static void added##S(void) { \
    rm_paraxial_complex##S q = {0, 1}; \
    rm_paraxial_complex##S bad = {0, 0}; \
    rm_paraxial_ray_matrix##S m = {0, 1, -1, 0}; \
    rm_paraxial_ray_matrix##S lens = {1, 0, -2, 1}; \
    rm_paraxial_ray_matrix##S out; \
    rm_paraxial_image##S image; \
    T value = 17; \
    T first = 17; \
    T second = 19; \
    check(rm_paraxial_mode_overlap##S(&q, &q, &value, NULL) == 0 && value == 1, "overlap" #S); \
    check(rm_paraxial_mode_overlap##S(&bad, &q, &value, NULL) == 257, "overlap error" #S); \
    check(rm_paraxial_mode_matching_distances##S(1, 1, (T)3.141592653589793, 1, 1, &first, &second, NULL) == 0 && first == (T)3.141592653589793 && second == first, "matching" #S); \
    check(rm_paraxial_mode_matching_distances##S(0, 1, 4, 1, 1, &first, &second, NULL) == 257, "matching error" #S); \
    check(rm_paraxial_system_image##S(&lens, (T)-0.5, &image, NULL) == 0 && image.distance == (T)0.25 && image.magnification == (T)0.5, "system image" #S); \
    check(rm_paraxial_system_image##S(&lens, (T)0.5, &image, NULL) == 2, "system image error" #S); \
    check(rm_paraxial_matrix_from_cardinal##S(2, 0, 0, 1, 1, &out, NULL) == 0 && out.a == 1 && out.b == 0 && out.c == -2 && out.d == 1, "inverse cardinal" #S); \
    check(rm_paraxial_matrix_from_cardinal##S(0, 0, 0, 1, 1, &out, NULL) == 2, "inverse cardinal error" #S); \
    check(rm_paraxial_round_trip_stability##S(&m, &value, NULL) == 0 && value == 0, "round trip stability" #S); \
    check(rm_paraxial_round_trip_stability##S(&lens, &value, NULL) == 2, "round trip stability error" #S); \
    check(rm_paraxial_round_trip_q##S(&m, &q, NULL) == 0 && q.re == 0 && q.im == 1, "round trip q" #S); \
    check(rm_paraxial_round_trip_q##S(&lens, &q, NULL) == 2, "round trip q error" #S); \
    check(rm_paraxial_round_trip_gouy##S(&m, &value, NULL) == 0 && value == (T)1.5707963267948966, "round trip gouy" #S); \
    check(rm_paraxial_round_trip_gouy##S(&lens, &value, NULL) == 2, "round trip gouy error" #S); \
}

ADDED(, double)
ADDED(_f32, float)

/* Given exact cases and invalid inputs, all seven paired exports preserve the C contract. */
#define REMAINING(S, T) static void remaining##S(void) { \
    T value = 17; T second = 19; \
    const T c[] = {0}; const T indices[] = {1, 1}; const T gaps[] = {0}; \
    rm_paraxial_ray##S ray = {0, 0}; \
    rm_paraxial_ray_matrix##S m = {1, (T)0.5, 0, 1}; rm_paraxial_ray_matrix##S out; \
    rm_paraxial_seidel_sums##S sums; \
    check(rm_paraxial_rayleigh_range_m2##S(1, (T)3.141592653589793, 1, 1, &value, NULL) == 0 && value == 1, "M2 range" #S); \
    check(rm_paraxial_rayleigh_range_m2##S(1, 1, 1, 0, &value, NULL) == 1025, "M2 range error" #S); \
    check(rm_paraxial_divergence_half_angle_m2##S(1, (T)3.141592653589793, 1, 1, &value, NULL) == 0 && value == 1, "M2 angle" #S); \
    check(rm_paraxial_divergence_half_angle_m2##S(1, 1, 1, 0, &value, NULL) == 1025, "M2 angle error" #S); \
    check(rm_paraxial_gouy_phase_hermite_gauss##S(1, 0, UINT32_MAX, UINT32_MAX, &value, NULL) == 0 && value == 0, "HG phase" #S); \
    check(rm_paraxial_gouy_phase_hermite_gauss##S(0, 0, 0, 0, &value, NULL) == 257, "HG error" #S); \
    check(rm_paraxial_gouy_phase_laguerre_gauss##S(1, 0, UINT32_MAX, INT32_MIN, &value, NULL) == 0 && value == 0, "LG phase" #S); \
    check(rm_paraxial_gouy_phase_laguerre_gauss##S(0, 0, 0, 0, &value, NULL) == 257, "LG error" #S); \
    check(rm_paraxial_achromat_powers##S(1, 60, 30, &value, &second, NULL) == 0 && value == 2 && second == -1, "achromat" #S); \
    check(rm_paraxial_achromat_powers##S(1, 60, 60, &value, &second, NULL) == 769, "achromat error" #S); \
    check(rm_paraxial_matrix_power##S(&m, 4, &out, NULL) == 0 && out.a == 1 && out.b == 2 && out.c == 0 && out.d == 1, "matrix power" #S); \
    check(rm_paraxial_matrix_power##S(NULL, 4, &out, NULL) == 259, "matrix power error" #S); \
    check(rm_paraxial_system_seidel##S(c, 1, indices, 2, gaps, 0, &ray, &ray, &sums, NULL) == 0 && sums.spherical == 0 && sums.coma == 0 && sums.astigmatism == 0 && sums.petzval == 0 && sums.distortion == 0, "system Seidel" #S); \
    check(rm_paraxial_system_seidel##S(c, 1, indices, 1, gaps, 0, &ray, &ray, &sums, NULL) == 769, "system Seidel error" #S); }
REMAINING(, double)
REMAINING(_f32, float)

/* Given the ten functions formerly absent from replay, C99 declarations link in both widths. */
#define REPLAY_GAPS(S, T) static void replay_gaps##S(void) { \
    rm_paraxial_error_detail d; \
    rm_paraxial_ray##S ray = {1, (T)0.1}; \
    rm_paraxial_ray##S result; \
    rm_paraxial_ray_matrix##S matrix; \
    rm_paraxial_seidel_sums##S sums = {1, 2, 3, 4, 5}; \
    rm_paraxial_seidel_sums##S shifted; \
    T value = 0; \
    VALID_CALL(rm_paraxial_abbe_number##S((T)1.5, (T)1.6, (T)1.4, &value, &d), isfinite(value)); \
    VALID_CALL(rm_paraxial_partial_dispersion##S((T)1.6, (T)1.4, (T)1.6, (T)1.4, &value, &d), isfinite(value)); \
    VALID_CALL(rm_paraxial_axial_colour##S(1, 50, &value, &d), isfinite(value)); \
    VALID_CALL(rm_paraxial_secondary_spectrum##S(1, (T)0.5, 50, (T)0.4, 30, &value, &d), isfinite(value)); \
    VALID_CALL(rm_paraxial_grin_medium##S(1, (T)0.5, &matrix, &d), FINITE_M(matrix)); \
    VALID_CALL(rm_paraxial_real_refract##S(0, 1, (T)1.5, &ray, &result, &d), isfinite(result.height) && isfinite(result.slope)); \
    VALID_CALL(rm_paraxial_real_transfer##S(1, &ray, &result, &d), isfinite(result.height) && isfinite(result.slope)); \
    VALID_CALL(rm_paraxial_stop_shift_seidel##S(&sums, (T)0.5, &shifted, &d), isfinite(shifted.distortion)); \
    VALID_CALL(rm_paraxial_thin_lens_seidel##S(1, (T)1.5, 0, 0, 1, 1, &shifted, &d), isfinite(shifted.spherical)); \
    VALID_CALL(rm_paraxial_best_form_shape##S((T)1.5, 0, &value, &d), isfinite(value)); \
}
REPLAY_GAPS(, double)
REPLAY_GAPS(_f32, float)

int main(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"
    };
    int32_t code;
    replay_gaps();
    replay_gaps_f32();
    remaining();
    remaining_f32();
    added();
    added_f32();
    detail_layout();
    detail_errors();
    detail_errors_f32();
    valid_optics();
    valid_optics_f32();
    PRECISION(, double);
    PRECISION(_f32, float);
    check(rm_paraxial_error_kind(257) == 1, "positioned kind");
    check(strcmp(rm_paraxial_error_kind_name(257), "invalid_input") == 0, "positioned name");
    for (code = 0; code <= 5; ++code) {
        check(rm_paraxial_error_kind(code) == code, names[code]);
        check(strcmp(rm_paraxial_error_kind_name(code), names[code]) == 0, names[code]);
    }
    /* Given positioned rare statuses, decoding retains the header kind and name. */
    check(rm_paraxial_error_kind(259) == RM_PARAXIAL_NULL_POINTER, "positioned null kind");
    check(strcmp(rm_paraxial_error_kind_name(259), "null_pointer") == 0, "positioned null name");
    check(rm_paraxial_error_kind(260) == RM_PARAXIAL_PANIC, "positioned panic kind");
    check(strcmp(rm_paraxial_error_kind_name(260), "panic") == 0, "positioned panic name");
    check(rm_paraxial_error_kind(261) == RM_PARAXIAL_UNKNOWN_ERROR, "positioned unknown kind");
    check(strcmp(rm_paraxial_error_kind_name(261), "unknown_error") == 0, "positioned unknown name");
    check(strcmp(rm_paraxial_error_kind_name(99), "unknown") == 0, "unknown name");
    check(rm_paraxial_version()[0] != '\0', "version");
    (void)printf("%u checks\n", checks);
    return failed;
}
