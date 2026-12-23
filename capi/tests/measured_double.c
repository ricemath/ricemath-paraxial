/* C99 checks of the double-precision measured calls (_u) and the linked-input calls (_propagate). */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_paraxial.h"
#include "ricemath_paraxial_uncertain.h"

static int failures = 0;
#define CHECK(cond) do { if (!(cond)) { printf("FAIL line %d: %s\n", __LINE__, #cond); failures++; } } while (0)

static int same_bits(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }
static int close_to(double a, double b, double rel) { return fabs(a - b) <= rel * fabs(b) + 1e-300; }

/* Given plain and measured calls, when run on one input, then the nominal bits are identical. */
static void nominal_bits_and_std(void) {
    rm_measured w = {1e-3, 1e-5}, l = {1e-6, 0.0}, n = {1.0, 0.0};
    rm_measured_out out;
    rm_paraxial_error_detail d;
    double plain;
    CHECK(rm_paraxial_rayleigh_range(1e-3, 1e-6, 1.0, &plain, &d) == 0);
    CHECK(rm_paraxial_rayleigh_range_u(w, l, n, &out, &d) == 0);
    CHECK(same_bits(out.value, plain));
    CHECK(out.note == 0);
    /* z = pi w^2 n / lambda: relative std is 2 u_w / w */
    CHECK(close_to(out.std_dev, 2.0 * 1e-5 / 1e-3 * plain, 1e-12));
}

/* Given values, std_dev and corr, when _propagate runs, then the variance is the full gradient sum. */
static void propagate_linked(void) {
    double v[3] = {1e-3, 1e-6, 1.0}, s[3] = {1e-5, 2e-8, 0.01};
    double corr[9] = {1, 0.5, 0, 0.5, 1, 0, 0, 0, 1};
    double grad[3], var = 0.0, ident = 0.0;
    rm_measured_out out, out_u;
    rm_paraxial_error_detail d;
    int i, j;
    rm_measured a = {v[0], s[0]}, b = {v[1], s[1]}, c = {v[2], s[2]};
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, corr, &out, grad, &d) == 0);
    for (i = 0; i < 3; i++) for (j = 0; j < 3; j++) var += grad[i] * grad[j] * s[i] * s[j] * corr[3 * i + j];
    CHECK(close_to(out.std_dev, sqrt(var), 1e-12));
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, NULL, &out, grad, &d) == 0);
    for (i = 0; i < 3; i++) ident += grad[i] * grad[i] * s[i] * s[i];
    CHECK(close_to(out.std_dev, sqrt(ident), 1e-12));
    CHECK(rm_paraxial_rayleigh_range_u(a, b, c, &out_u, &d) == 0);
    CHECK(same_bits(out_u.std_dev, out.std_dev) || close_to(out_u.std_dev, out.std_dev, 1e-12));
    /* exact inputs: zero uncertainty, gradient still reported */
    s[0] = s[1] = s[2] = 0.0;
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, NULL, &out, grad, &d) == 0);
    CHECK(out.std_dev == 0.0);
    CHECK(grad[0] != 0.0);
}

/* Given a bad std_dev or a null pointer, when called with sentinel outputs, then outputs are unchanged. */
static void atomic_errors(void) {
    rm_measured good = {1e-3, 1e-5}, bad = {1e-6, -1.0}, nan_in = {1.0, NAN};
    rm_measured_out out = {7.0, 8.0, 9};
    rm_paraxial_error_detail d;
    double v[3] = {1e-3, 1e-6, 1.0}, s[3] = {1e-5, 0.0, 0.0}, grad[3] = {5, 5, 5};
    int32_t st = rm_paraxial_rayleigh_range_u(good, bad, nan_in, &out, &d);
    CHECK(st == 1 + 256 * 2);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(out.value == 7.0 && out.std_dev == 8.0 && out.note == 9);
    st = rm_paraxial_rayleigh_range_u(good, good, nan_in, &out, &d);
    CHECK(st == 1 + 256 * 3);
    CHECK(out.note == 9);
    s[1] = INFINITY;
    st = rm_paraxial_rayleigh_range_propagate(v, s, NULL, &out, grad, &d);
    CHECK(st == 1 + 256 * 2);
    CHECK(grad[0] == 5.0 && out.note == 9);
    s[1] = 0.0;
    CHECK(rm_paraxial_rayleigh_range_propagate(NULL, s, NULL, &out, grad, &d) != 0);
    CHECK(rm_paraxial_rayleigh_range_propagate(v, s, NULL, NULL, grad, &d) != 0);
    CHECK(rm_paraxial_rayleigh_range_u(good, good, good, NULL, &d) != 0);
    /* a plain nominal error keeps its plain status */
    good.value = -1.0;
    CHECK(rm_paraxial_rayleigh_range_u(good, good, nan_in, &out, &d) != 0);
    CHECK(out.note == 9);
    good.value = 1e-3;
    nan_in.std_dev = 0.0;
    nan_in.value = -1.0;
    {
        double plain;
        rm_paraxial_error_detail pd;
        int32_t plain_status = rm_paraxial_rayleigh_range(1e-3, 1e-3, -1.0, &plain, &pd);
        CHECK(rm_paraxial_rayleigh_range_u(good, good, nan_in, &out, &d) == plain_status);
    }
}

/* Given a nominal value within two std_dev of its limit, then status is 0 and the note names the input. */
static void warnings(void) {
    rm_measured w = {1e-3, 1e-5}, l = {1e-6, 0.0}, n = {1.0, 0.6};
    rm_measured_out out;
    rm_paraxial_error_detail d;
    CHECK(rm_paraxial_rayleigh_range_u(w, l, n, &out, &d) == 0);
    CHECK(out.note == 1 + 256 * 3);
    CHECK(strncmp(rm_paraxial_note_text(out.note), "near_limit", 10) == 0);
    n.std_dev = 0.1;
    CHECK(rm_paraxial_rayleigh_range_u(w, l, n, &out, &d) == 0);
    CHECK(out.note == 0);
}

/* Given record inputs and outputs, when called, then fields follow the plain order. */
static void records(void) {
    rm_paraxial_measured_ray_matrix m = {{1.0, 0.0}, {0.5, 0.0}, {-2.0, 0.01}, {0.0, 0.0}};
    rm_paraxial_measured_out_image img;
    rm_paraxial_measured_out_ray_matrix mat;

    rm_paraxial_image plain_i;
    rm_paraxial_error_detail d;
    rm_measured dist = {0.3, 0.001};
    m.d.value = 1.0;
    {
        rm_paraxial_ray_matrix pm = {1.0, 0.5, -2.0, 1.0};
        CHECK(rm_paraxial_system_image(&pm, 0.3, &plain_i, &d) == 0);
    }
    CHECK(rm_paraxial_system_image_u(&m, dist, &img, &d) == 0);
    CHECK(same_bits(img.distance.value, plain_i.distance));
    CHECK(same_bits(img.magnification.value, plain_i.magnification));
    CHECK(rm_paraxial_system_image_u(NULL, dist, &img, &d) != 0);
    CHECK(rm_paraxial_propagation_u(dist, &mat, &d) == 0);
    CHECK(mat.a.value == 1.0 && mat.b.value == 0.3 && close_to(mat.b.std_dev, 0.001, 1e-15) && mat.a.std_dev == 0.0);
}

static void *worker(void *arg) {
    int round;
    int *bad = (int *)arg;
    for (round = 0; round < 200; round++) {
        rm_measured w = {1e-3, 1e-5}, l = {1e-6, 0.0}, n = {1.0, 0.0}, neg = {1.0, -1.0};
        rm_measured_out out, keep = {1.0, 2.0, 3};
        rm_paraxial_error_detail d;
        if (rm_paraxial_rayleigh_range_u(w, l, n, &out, &d) != 0 || out.note != 0) (*bad)++;
        if (rm_paraxial_rayleigh_range_u(w, l, neg, &keep, &d) != 1 + 256 * 3 || keep.note != 3 || strcmp(d.field, "std_dev") != 0) (*bad)++;
    }
    return NULL;
}

static void threads(void) {
    pthread_t t[4];
    int bad[4] = {0, 0, 0, 0}, i;
    for (i = 0; i < 4; i++) pthread_create(&t[i], NULL, worker, &bad[i]);
    for (i = 0; i < 4; i++) { pthread_join(t[i], NULL); CHECK(bad[i] == 0); }
}

int main(void) {
    nominal_bits_and_std();
    propagate_linked();
    atomic_errors();
    warnings();
    records();
    threads();
    if (failures) { printf("%d failures\n", failures); return 1; }
    printf("measured_double ok\n");
    return 0;
}
