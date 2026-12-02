/* C99 checks of the generated declarations against the Rust static library. */
#include "ricemath_paraxial.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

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
    LAYOUT(rm_paraxial_cardinal_points##S, back_nodal_point, 7, 6, T); \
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

int main(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"
    };
    int32_t code;
    PRECISION(, double);
    PRECISION(_f32, float);
    check(rm_paraxial_error_kind(257) == 1, "positioned kind");
    check(strcmp(rm_paraxial_error_kind_name(257), "invalid_input") == 0, "positioned name");
    for (code = 0; code <= 5; ++code) {
        check(rm_paraxial_error_kind(code) == code, names[code]);
        check(strcmp(rm_paraxial_error_kind_name(code), names[code]) == 0, names[code]);
    }
    check(strcmp(rm_paraxial_error_kind_name(99), "unknown") == 0, "unknown name");
    check(rm_paraxial_version()[0] != '\0', "version");
    (void)printf("%u checks\n", checks);
    return failed;
}
