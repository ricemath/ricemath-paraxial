/* C99 checks of the double-precision measured calls (_u) and the linked-input calls (_propagate). */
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

static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}
static int close_to(double a, double b, double rel) {
    return fabs(a - b) <= rel * fabs(b) + 1e-300;
}

/* Given plain and measured calls, when run on one input, then the nominal bits are identical. */
static void nominal_bits_and_std(void) {
    rm_measured w = {1e-3, 1e-5};
    rm_measured l = {1e-6, 0.0};
    rm_measured n = {1.0, 0.0};
    rm_measured_out out;
    rm_paraxial_error_detail d;
    double plain = 0.0;
    CHECK(rm_paraxial_rayleigh_range(1e-3, 1e-6, 1.0, &plain, &d) == 0);
    CHECK(rm_paraxial_rayleigh_range_u(w, l, n, &out, &d) == 0);
    CHECK(same_bits(out.value, plain));
    CHECK(out.note == 0);
    CHECK(close_to(out.std_dev, 2.0 * 1e-5 / 1e-3 * plain, 1e-12));
}

static double quadratic_form(const double *grad, const double *s, const double *corr, int n) {
    double var = 0.0;
    int i;
    int j;
    for (i = 0; i < n; i++) {
        for (j = 0; j < n; j++) {
            double r = 0.0;
            if (corr != NULL) {
                r = corr[n * i + j];
            } else if (i == j) {
                r = 1.0;
            }
            var += grad[i] * grad[j] * s[i] * s[j] * r;
        }
    }
    return var;
}

/* Given values, std_dev and corr, when _propagate runs, then the variance is the full gradient sum. */
static void propagate_linked(void) {
    const double v[3] = {1e-3, 1e-6, 1.0};
    const double s[3] = {1e-5, 2e-8, 0.01};
    const double corr[9] = {1, 0.5, 0, 0.5, 1, 0, 0, 0, 1};
    double grad[3] = {0.0, 0.0, 0.0};
    rm_measured_out out;
    rm_paraxial_error_detail d;
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, corr, &out, grad, &d) == 0);
    CHECK(close_to(out.std_dev, sqrt(quadratic_form(grad, s, corr, 3)), 1e-12));
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, NULL, &out, grad, &d) == 0);
    CHECK(close_to(out.std_dev, sqrt(quadratic_form(grad, s, NULL, 3)), 1e-12));
}

/* Given independent inputs, when _u and _propagate (NULL corr) run, then the deviations agree. */
static void u_matches_propagate(void) {
    const double v[3] = {1e-3, 1e-6, 1.0};
    const double s[3] = {1e-5, 2e-8, 0.01};
    rm_measured a = {v[0], s[0]};
    rm_measured b = {v[1], s[1]};
    rm_measured c = {v[2], s[2]};
    rm_measured_out out_u;
    rm_measured_out out_p;
    rm_paraxial_error_detail d;
    CHECK(rm_paraxial_rayleigh_range_u(a, b, c, &out_u, &d) == 0);
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, NULL, &out_p, NULL, &d) == 0);
    CHECK(close_to(out_u.std_dev, out_p.std_dev, 1e-12));
    CHECK(same_bits(out_u.value, out_p.value));
}

/* Given exact inputs, when _propagate runs, then the deviation is zero and the gradient is reported. */
static void exact_inputs(void) {
    const double v[3] = {1e-3, 1e-6, 1.0};
    const double s[3] = {0.0, 0.0, 0.0};
    double grad[3] = {0.0, 0.0, 0.0};
    rm_measured_out out;
    rm_paraxial_error_detail d;
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, NULL, &out, grad, &d) == 0);
    CHECK(out.std_dev == 0.0);
    CHECK(grad[0] != 0.0);
}

/* Given a bad std_dev, when either form runs, then the status names the input and outputs are kept. */
static void bad_std_dev(void) {
    rm_measured good = {1e-3, 1e-5};
    rm_measured bad = {1e-6, -1.0};
    rm_measured nan_in = {1.0, NAN};
    rm_measured_out out = {7.0, 8.0, 9};
    rm_paraxial_error_detail d;
    const double v[3] = {1e-3, 1e-6, 1.0};
    const double s[3] = {1e-5, INFINITY, 0.0};
    double grad[3] = {5.0, 5.0, 5.0};
    CHECK(rm_paraxial_rayleigh_range_u(good, bad, nan_in, &out, &d) == 1 + 256 * 2);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(out.value == 7.0 && out.std_dev == 8.0 && out.note == 9);
    CHECK(rm_paraxial_rayleigh_range_u(good, good, nan_in, &out, &d) == 1 + 256 * 3);
    CHECK(out.note == 9);
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, NULL, &out, grad, &d) == 1 + 256 * 2);
    CHECK(grad[0] == 5.0 && out.note == 9);
}

/* Given a null pointer, when either form runs, then the status is the null-pointer status. */
static void null_pointers(void) {
    rm_measured good = {1e-3, 1e-5};
    rm_measured_out out = {7.0, 8.0, 9};
    rm_paraxial_error_detail d;
    const double v[3] = {1e-3, 1e-6, 1.0};
    const double s[3] = {1e-5, 0.0, 0.0};
    double grad[3] = {5.0, 5.0, 5.0};
    CHECK(rm_paraxial_rayleigh_range_propagate(NULL, s, NULL, &out, grad, &d) % 256 == 3);
    CHECK(rm_paraxial_rayleigh_range_propagate(v, NULL, NULL, &out, grad, &d) % 256 == 3);
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, NULL, NULL, grad, &d) % 256 == 3);
    CHECK(rm_paraxial_rayleigh_range_u(good, good, good, NULL, &d) % 256 == 3);
    CHECK(out.note == 9 && grad[0] == 5.0);
}

/* Given an invalid nominal input, when _u runs, then the plain status is kept. */
static void plain_error_kept(void) {
    rm_measured good = {1e-3, 1e-5};
    rm_measured negative = {-1.0, 0.0};
    rm_measured_out out = {7.0, 8.0, 9};
    rm_paraxial_error_detail d;
    rm_paraxial_error_detail pd;
    double plain = 0.0;
    int32_t plain_status = rm_paraxial_rayleigh_range(1e-3, 1e-3, -1.0, &plain, &pd);
    CHECK(plain_status != 0);
    CHECK(rm_paraxial_rayleigh_range_u(good, good, negative, &out, &d) == plain_status);
    CHECK(out.note == 9);
}

/* Given a nominal value within two std_dev of its limit, then status is 0 and the note names it. */
static void warnings(void) {
    rm_measured w = {1e-3, 1e-5};
    rm_measured l = {1e-6, 0.0};
    rm_measured n = {1.0, 0.6};
    rm_measured_out out;
    rm_paraxial_error_detail d;
    CHECK(rm_paraxial_rayleigh_range_u(w, l, n, &out, &d) == 0);
    CHECK(out.note == 1 + 256 * 3);
    CHECK(strncmp(rm_paraxial_note_text(out.note), "near_limit", 10) == 0);
    n.std_dev = 0.1;
    CHECK(rm_paraxial_rayleigh_range_u(w, l, n, &out, &d) == 0);
    CHECK(out.note == 0);
}

/* Given a record input and output, when called, then fields follow the plain order. */
static void record_image(void) {
    rm_paraxial_measured_ray_matrix m = {{1.0, 0.0}, {0.5, 0.0}, {-2.0, 0.01}, {1.0, 0.0}};
    rm_paraxial_ray_matrix pm = {1.0, 0.5, -2.0, 1.0};
    rm_paraxial_measured_out_image img;
    rm_paraxial_image plain_i;
    rm_paraxial_error_detail d;
    rm_measured dist = {0.3, 0.001};
    CHECK(rm_paraxial_system_image(&pm, 0.3, &plain_i, &d) == 0);
    CHECK(rm_paraxial_system_image_u(&m, dist, &img, &d) == 0);
    CHECK(same_bits(img.distance.value, plain_i.distance));
    CHECK(same_bits(img.magnification.value, plain_i.magnification));
    CHECK(rm_paraxial_system_image_u(NULL, dist, &img, &d) % 256 == 3);
}

/* Given a matrix output, when called, then each field has its value and deviation. */
static void record_matrix(void) {
    rm_paraxial_measured_out_ray_matrix mat;
    rm_paraxial_error_detail d;
    rm_measured dist = {0.3, 0.001};
    CHECK(rm_paraxial_propagation_u(dist, &mat, &d) == 0);
    CHECK(mat.a.value == 1.0 && mat.a.std_dev == 0.0);
    CHECK(mat.b.value == 0.3 && close_to(mat.b.std_dev, 0.001, 1e-15));
}

static void *worker(void *arg) {
    int round;
    int *bad = (int *)arg;
    for (round = 0; round < 200; round++) {
        rm_measured w = {1e-3, 1e-5};
        rm_measured l = {1e-6, 0.0};
        rm_measured n = {1.0, 0.0};
        rm_measured neg = {1.0, -1.0};
        rm_measured_out out;
        rm_measured_out keep = {1.0, 2.0, 3};
        rm_paraxial_error_detail d;
        int32_t ok = rm_paraxial_rayleigh_range_u(w, l, n, &out, &d);
        int32_t rejected = rm_paraxial_rayleigh_range_u(w, l, neg, &keep, &d);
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
    rm_paraxial_measured_ray_matrix m1 = {{1, 0.01}, {2, 0}, {3, 0}, {4, 0.02}};
    rm_paraxial_measured_ray_matrix m2 = {{5, 0}, {6, 0}, {7, 0}, {8, 0}};
    rm_paraxial_ray_matrix p1 = {1, 2, 3, 4};
    rm_paraxial_ray_matrix p2 = {5, 6, 7, 8};
    rm_paraxial_ray_matrix plain;
    rm_paraxial_measured_out_ray_matrix out;
    rm_paraxial_error_detail d;
    const double v[8] = {1, 2, 3, 4, 5, 6, 7, 8};
    const double s[8] = {0.01, 0, 0, 0.02, 0, 0, 0, 0};
    const double s_bad[8] = {-1.0, 0, 0, 0.02, 0, 0, 0, 0};
    double grad[32];
    rm_measured_out det;
    CHECK(rm_paraxial_compose(&p2, &p1, &plain, &d) == 0);
    CHECK(rm_paraxial_compose_u(&m2, &m1, &out, &d) == 0);
    CHECK(same_bits(out.a.value, plain.a) && same_bits(out.d.value, plain.d));
    CHECK(out.a.note == 0 && out.a.std_dev > 0.0);
    CHECK(rm_paraxial_compose_propagate(v, s, NULL, &out, grad, &d) == 0);
    CHECK(grad[0] == 5.0 && grad[4] == 1.0);
    CHECK(rm_paraxial_determinant_u(&m1, &det, &d) == 0);
    CHECK(det.value == -2.0 && det.std_dev > 0.0);
    det.value = 7.0;
    CHECK(rm_paraxial_determinant_propagate(v, s_bad, NULL, &det, NULL, &d) == 1 + 256);
    CHECK(det.value == 7.0 && strcmp(d.field, "std_dev") == 0);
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
    printf("measured_double ok\n");
    return 0;
}
