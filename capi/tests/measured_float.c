/* C99 checks of the float-precision measured calls (_u) and the linked-input calls (_propagate). */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_paraxial.h"
#include "ricemath_paraxial_uncertain.h"

static int failures = 0;

static void check(int condition, int line) {
    if (!condition) {
        printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(cond) check((cond), __LINE__)

static int same_bits(float a, float b) {
    uint32_t x = 0;
    uint32_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}
static int close_to(float a, float b, float rel) {
    return fabsf(a - b) <= rel * fabsf(b) + 1e-30f;
}

/* Given plain and measured calls, when run on one input, then the nominal bits are identical. */
static void nominal_bits_and_std(void) {
    rm_measured_f32 w = {1e-3f, 1e-5f};
    rm_measured_f32 l = {1e-6f, 0.0f};
    rm_measured_f32 n = {1.0f, 0.0f};
    rm_measured_out_f32 out;
    rm_paraxial_error_detail d;
    float plain = 0.0f;
    CHECK(rm_paraxial_rayleigh_range_f32(1e-3f, 1e-6f, 1.0f, &plain, &d) == 0);
    CHECK(rm_paraxial_rayleigh_range_f32_u(w, l, n, &out, &d) == 0);
    CHECK(same_bits(out.value, plain));
    CHECK(out.note == 0);
    CHECK(close_to(out.std_dev, 2.0f * 1e-5f / 1e-3f * plain, 1e-4f));
}

static float quadratic_form(const float *grad, const float *s, const float *corr, int n) {
    float var = 0.0f;
    int i;
    int j;
    for (i = 0; i < n; i++) {
        for (j = 0; j < n; j++) {
            float r = 0.0f;
            if (corr != NULL) {
                r = corr[n * i + j];
            } else if (i == j) {
                r = 1.0f;
            }
            var += grad[i] * grad[j] * s[i] * s[j] * r;
        }
    }
    return var;
}

/* Given values, std_dev and corr, when _propagate runs, then the variance is the full gradient sum. */
static void propagate_linked(void) {
    const float v[3] = {1e-3f, 1e-6f, 1.0f};
    const float s[3] = {1e-5f, 2e-8f, 0.01f};
    const float corr[9] = {1, 0.5f, 0, 0.5f, 1, 0, 0, 0, 1};
    float grad[3] = {0.0f, 0.0f, 0.0f};
    rm_measured_out_f32 out;
    rm_paraxial_error_detail d;
    CHECK(rm_paraxial_rayleigh_range_f32_propagate(v, s, corr, &out, grad, &d) == 0);
    CHECK(close_to(out.std_dev, sqrtf(quadratic_form(grad, s, corr, 3)), 1e-4f));
    CHECK(rm_paraxial_rayleigh_range_f32_propagate(v, s, NULL, &out, grad, &d) == 0);
    CHECK(close_to(out.std_dev, sqrtf(quadratic_form(grad, s, NULL, 3)), 1e-4f));
}

/* Given independent inputs, when _u and _propagate (NULL corr) run, then the deviations agree. */
static void u_matches_propagate(void) {
    const float v[3] = {1e-3f, 1e-6f, 1.0f};
    const float s[3] = {1e-5f, 2e-8f, 0.01f};
    rm_measured_f32 a = {v[0], s[0]};
    rm_measured_f32 b = {v[1], s[1]};
    rm_measured_f32 c = {v[2], s[2]};
    rm_measured_out_f32 out_u;
    rm_measured_out_f32 out_p;
    rm_paraxial_error_detail d;
    CHECK(rm_paraxial_rayleigh_range_f32_u(a, b, c, &out_u, &d) == 0);
    CHECK(rm_paraxial_rayleigh_range_f32_propagate(v, s, NULL, &out_p, NULL, &d) == 0);
    CHECK(close_to(out_u.std_dev, out_p.std_dev, 1e-5f));
    CHECK(same_bits(out_u.value, out_p.value));
}

/* Given exact inputs, when _propagate runs, then the deviation is zero and the gradient is reported. */
static void exact_inputs(void) {
    const float v[3] = {1e-3f, 1e-6f, 1.0f};
    const float s[3] = {0.0f, 0.0f, 0.0f};
    float grad[3] = {0.0f, 0.0f, 0.0f};
    rm_measured_out_f32 out;
    rm_paraxial_error_detail d;
    CHECK(rm_paraxial_rayleigh_range_f32_propagate(v, s, NULL, &out, grad, &d) == 0);
    CHECK(out.std_dev == 0.0f);
    CHECK(grad[0] != 0.0f);
}

/* Given a bad std_dev, when either form runs, then the status names the input and outputs are kept. */
static void bad_std_dev(void) {
    rm_measured_f32 good = {1e-3f, 1e-5f};
    rm_measured_f32 bad = {1e-6f, -1.0f};
    rm_measured_f32 nan_in = {1.0f, NAN};
    rm_measured_out_f32 out = {7.0f, 8.0f, 9};
    rm_paraxial_error_detail d;
    const float v[3] = {1e-3f, 1e-6f, 1.0f};
    const float s[3] = {1e-5f, INFINITY, 0.0f};
    float grad[3] = {5.0f, 5.0f, 5.0f};
    CHECK(rm_paraxial_rayleigh_range_f32_u(good, bad, nan_in, &out, &d) == 1 + 256 * 2);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(out.value == 7.0f && out.std_dev == 8.0f && out.note == 9);
    CHECK(rm_paraxial_rayleigh_range_f32_u(good, good, nan_in, &out, &d) == 1 + 256 * 3);
    CHECK(out.note == 9);
    CHECK(rm_paraxial_rayleigh_range_f32_propagate(v, s, NULL, &out, grad, &d) == 1 + 256 * 2);
    CHECK(grad[0] == 5.0f && out.note == 9);
}

/* Given a null pointer, when either form runs, then the status is the null-pointer status. */
static void null_pointers(void) {
    rm_measured_f32 good = {1e-3f, 1e-5f};
    rm_measured_out_f32 out = {7.0f, 8.0f, 9};
    rm_paraxial_error_detail d;
    const float v[3] = {1e-3f, 1e-6f, 1.0f};
    const float s[3] = {1e-5f, 0.0f, 0.0f};
    float grad[3] = {5.0f, 5.0f, 5.0f};
    CHECK(rm_paraxial_rayleigh_range_f32_propagate(NULL, s, NULL, &out, grad, &d) % 256 == 3);
    CHECK(rm_paraxial_rayleigh_range_f32_propagate(v, NULL, NULL, &out, grad, &d) % 256 == 3);
    CHECK(rm_paraxial_rayleigh_range_f32_propagate(v, s, NULL, NULL, grad, &d) % 256 == 3);
    CHECK(rm_paraxial_rayleigh_range_f32_u(good, good, good, NULL, &d) % 256 == 3);
    CHECK(out.note == 9 && grad[0] == 5.0f);
}

/* Given an invalid nominal input, when _u runs, then the plain status is kept. */
static void plain_error_kept(void) {
    rm_measured_f32 good = {1e-3f, 1e-5f};
    rm_measured_f32 negative = {-1.0f, 0.0f};
    rm_measured_out_f32 out = {7.0f, 8.0f, 9};
    rm_paraxial_error_detail d;
    rm_paraxial_error_detail pd;
    float plain = 0.0f;
    int32_t plain_status = rm_paraxial_rayleigh_range_f32(1e-3f, 1e-3f, -1.0f, &plain, &pd);
    CHECK(plain_status != 0);
    CHECK(rm_paraxial_rayleigh_range_f32_u(good, good, negative, &out, &d) == plain_status);
    CHECK(out.note == 9);
}

/* Given a nominal value within two std_dev of its limit, then status is 0 and the note names it. */
static void warnings(void) {
    rm_measured_f32 w = {1e-3f, 1e-5f};
    rm_measured_f32 l = {1e-6f, 0.0f};
    rm_measured_f32 n = {1.0f, 0.6f};
    rm_measured_out_f32 out;
    rm_paraxial_error_detail d;
    CHECK(rm_paraxial_rayleigh_range_f32_u(w, l, n, &out, &d) == 0);
    CHECK(out.note == 1 + 256 * 3);
    CHECK(strncmp(rm_paraxial_note_text(out.note), "near_limit", 10) == 0);
    n.std_dev = 0.1f;
    CHECK(rm_paraxial_rayleigh_range_f32_u(w, l, n, &out, &d) == 0);
    CHECK(out.note == 0);
}

/* Given a record input and output, when called, then fields follow the plain order. */
static void record_image(void) {
    rm_paraxial_measured_ray_matrix_f32 m = {{1.0f, 0.0f}, {0.5f, 0.0f}, {-2.0f, 0.01f}, {1.0f, 0.0f}};
    rm_paraxial_ray_matrix_f32 pm = {1.0f, 0.5f, -2.0f, 1.0f};
    rm_paraxial_measured_out_image_f32 img;
    rm_paraxial_image_f32 plain_i;
    rm_paraxial_error_detail d;
    rm_measured_f32 dist = {0.3f, 0.001f};
    CHECK(rm_paraxial_system_image_f32(&pm, 0.3f, &plain_i, &d) == 0);
    CHECK(rm_paraxial_system_image_f32_u(&m, dist, &img, &d) == 0);
    CHECK(same_bits(img.distance.value, plain_i.distance));
    CHECK(same_bits(img.magnification.value, plain_i.magnification));
    CHECK(rm_paraxial_system_image_f32_u(NULL, dist, &img, &d) % 256 == 3);
}

/* Given a matrix output, when called, then each field has its value and deviation. */
static void record_matrix(void) {
    rm_paraxial_measured_out_ray_matrix_f32 mat;
    rm_paraxial_error_detail d;
    rm_measured_f32 dist = {0.3f, 0.001f};
    CHECK(rm_paraxial_propagation_f32_u(dist, &mat, &d) == 0);
    CHECK(mat.a.value == 1.0f && mat.a.std_dev == 0.0f);
    CHECK(mat.b.value == 0.3f && close_to(mat.b.std_dev, 0.001f, 1e-5f));
}

static void *worker(void *arg) {
    int round;
    int *bad = (int *)arg;
    for (round = 0; round < 200; round++) {
        rm_measured_f32 w = {1e-3f, 1e-5f};
        rm_measured_f32 l = {1e-6f, 0.0f};
        rm_measured_f32 n = {1.0f, 0.0f};
        rm_measured_f32 neg = {1.0f, -1.0f};
        rm_measured_out_f32 out;
        rm_measured_out_f32 keep = {1.0f, 2.0f, 3};
        rm_paraxial_error_detail d;
        int32_t ok = rm_paraxial_rayleigh_range_f32_u(w, l, n, &out, &d);
        int32_t rejected = rm_paraxial_rayleigh_range_f32_u(w, l, neg, &keep, &d);
        *bad += (ok != 0 || out.note != 0);
        *bad += (rejected != 1 + 256 * 3 || keep.note != 3 || strcmp(d.field, "std_dev") != 0);
    }
    return NULL;
}

static void threads(void) {
    pthread_t t[4];
    int bad[4] = {0, 0, 0, 0};
    int i;
    for (i = 0; i < 4; i++) {
        CHECK(pthread_create(&t[i], NULL, worker, &bad[i]) == 0);
    }
    for (i = 0; i < 4; i++) {
        CHECK(pthread_join(t[i], NULL) == 0);
        CHECK(bad[i] == 0);
    }
}

static void grouped_matrix_calls(void) {
    rm_paraxial_measured_ray_matrix_f32 m1 = {{1, 0.01f}, {2, 0}, {3, 0}, {4, 0.02f}};
    rm_paraxial_measured_ray_matrix_f32 m2 = {{5, 0}, {6, 0}, {7, 0}, {8, 0}};
    rm_paraxial_ray_matrix_f32 p1 = {1, 2, 3, 4};
    rm_paraxial_ray_matrix_f32 p2 = {5, 6, 7, 8};
    rm_paraxial_ray_matrix_f32 plain;
    rm_paraxial_measured_out_ray_matrix_f32 out;
    rm_paraxial_error_detail d;
    const float v[8] = {1, 2, 3, 4, 5, 6, 7, 8};
    const float s[8] = {0.01f, 0, 0, 0.02f, 0, 0, 0, 0};
    const float s_bad[8] = {-1.0f, 0, 0, 0.02f, 0, 0, 0, 0};
    float grad[32];
    rm_measured_out_f32 det;
    CHECK(rm_paraxial_compose_f32(&p2, &p1, &plain, &d) == 0);
    CHECK(rm_paraxial_compose_f32_u(&m2, &m1, &out, &d) == 0);
    CHECK(same_bits(out.a.value, plain.a) && same_bits(out.d.value, plain.d));
    CHECK(out.a.note == 0 && out.a.std_dev > 0.0f);
    CHECK(rm_paraxial_compose_f32_propagate(v, s, NULL, &out, grad, &d) == 0);
    CHECK(grad[0] == 5.0f && grad[4] == 1.0f);
    CHECK(rm_paraxial_determinant_f32_u(&m1, &det, &d) == 0);
    CHECK(det.value == -2.0f && det.std_dev > 0.0f);
    det.value = 7.0f;
    CHECK(rm_paraxial_determinant_f32_propagate(v, s_bad, NULL, &det, NULL, &d) == 1 + 256);
    CHECK(det.value == 7.0f && strcmp(d.field, "std_dev") == 0);
}

int main(void) {
    grouped_matrix_calls();
    nominal_bits_and_std();
    propagate_linked();
    u_matches_propagate();
    exact_inputs();
    bad_std_dev();
    null_pointers();
    plain_error_kept();
    warnings();
    record_image();
    record_matrix();
    threads();
    if (failures != 0) {
        printf("%d failures\n", failures);
        return 1;
    }
    printf("measured_float ok\n");
    return 0;
}
