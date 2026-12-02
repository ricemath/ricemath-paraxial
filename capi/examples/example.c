/* C99 example whose output is checked against docs/c-api.md by the gate. */
#include "ricemath_paraxial.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    rm_paraxial_ray_matrix elements[3];
    rm_paraxial_ray_matrix matrix;
    rm_paraxial_waist waist;
    rm_paraxial_cardinal_points_result points;
    rm_paraxial_error_detail detail;
    double range;
    float range_f32;
    int32_t code;

    if (rm_paraxial_propagation(0.5, &elements[0], NULL) != 0 ||
        rm_paraxial_thin_lens(0.5, &elements[1], NULL) != 0 ||
        rm_paraxial_propagation(0.5, &elements[2], NULL) != 0 ||
        rm_paraxial_system_matrix(elements, 3, &matrix, NULL) != 0) {
        return 1;
    }
    (void)printf("system_matrix: %.17g %.17g %.17g %.17g\n",
                 matrix.a, matrix.b, matrix.c, matrix.d);
    if (rm_paraxial_rayleigh_range(1e-3, 633e-9, 1.0, &range, NULL) != 0) {
        return 1;
    }
    (void)printf("rayleigh_range: %.17g\n", range);
    if (rm_paraxial_cavity_waist(0.5, 1.0, 1.0, 633e-9, &waist, NULL) != 0) {
        return 1;
    }
    (void)printf("cavity_waist: %.17g %.17g\n", waist.radius, waist.position);
    if (rm_paraxial_thick_lens_matrix(0.02, -0.02, 0.005, 1.5, 1.0, &matrix, NULL) != 0 ||
        rm_paraxial_cardinal_points(&matrix, 1.0, 1.0, &points, NULL) != 0) {
        return 1;
    }
    (void)printf("cardinal_points: %.17g %.17g\n", points.power, points.back_focal_point);
    if (rm_paraxial_rayleigh_range_f32(1e-3f, 633e-9f, 1.0f, &range_f32, NULL) != 0) {
        return 1;
    }
    (void)printf("rayleigh_range_f32: %.9g\n", (double)range_f32);
    code = rm_paraxial_thin_lens(0, &matrix, &detail);
    (void)printf("thin_lens error: %" PRId32 " %" PRId32 " %" PRId32 " %s %s\n",
                 code, rm_paraxial_error_kind(code), code >> 8,
                 rm_paraxial_error_kind_name(code), detail.field);
    return 0;
}
