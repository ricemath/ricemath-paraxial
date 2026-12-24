/* Replay of tests/data/uncertain_reference.tsv through the _U entry points (.inc: not a separate unit). */
#include <math.h>
#define UR_SLOTS 12
#define UR_CELLS 8
typedef struct { double d; XLOPER12 *p; } UrSlot;
static XLOPER12 ur_ranges[UR_SLOTS];
static XLOPER12 ur_cells[UR_SLOTS][UR_CELLS];
/* The argument letters of each function that the reference table covers: B number, M four cells, P two cells. */
static const struct { const char *name; const char *letters; const char *outputs; } ur_shapes[] = {
    {"transform_q", "MP", "re,im"}, {"waist_after_system", "MPBBB", "radius,position"},
    {"cardinal_points", "MBB", "power,front_focal_point,back_focal_point,front_principal_point,back_principal_point,front_nodal_point,back_nodal_point"},
    {"g_parameter", "BB", "value"}, {"compose", "MM", "a,b,c,d"}, {"trace_ray", "MP", "height,slope"},
    {"determinant", "M", "value"}, {"rayleigh_range", "BBB", "value"}, {"beam_radius", "BBB", "value"},
    {"wavefront_curvature", "BB", "value"}, {"gouy_phase", "BB", "value"}, {"gouy_phase_one_pass", "BBB", "value"},
    {"cavity_waist", "BBBB", "radius,position"}, {"mirror_spot_radii", "BBBB", "spot_1,spot_2"},
};
static XLOPER12 *ur_call(void (*fn)(void), const char *letters, const UrSlot *s) {
#define UR_CASE(pattern, sig, ...) if (strcmp(letters, pattern) == 0) { typedef XLOPER12 *(WINAPI *Fn) sig; return ((Fn)fn)(__VA_ARGS__); }
    UR_CASE("M", (XLOPER12 *, XLOPER12 *), s[0].p, s[1].p)
    UR_CASE("BB", (double, double, double, double), s[0].d, s[1].d, s[2].d, s[3].d)
    UR_CASE("MM", (XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *), s[0].p, s[1].p, s[2].p, s[3].p)
    UR_CASE("MP", (XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *), s[0].p, s[1].p, s[2].p, s[3].p)
    UR_CASE("BBB", (double, double, double, double, double, double), s[0].d, s[1].d, s[2].d, s[3].d, s[4].d, s[5].d)
    UR_CASE("MBB", (XLOPER12 *, double, double, XLOPER12 *, double, double), s[0].p, s[1].d, s[2].d, s[3].p, s[4].d, s[5].d)
    UR_CASE("BBBB", (double, double, double, double, double, double, double, double), s[0].d, s[1].d, s[2].d, s[3].d, s[4].d, s[5].d, s[6].d, s[7].d)
    UR_CASE("MPBBB", (XLOPER12 *, XLOPER12 *, double, double, double, XLOPER12 *, XLOPER12 *, double, double, double), s[0].p, s[1].p, s[2].d, s[3].d, s[4].d, s[5].p, s[6].p, s[7].d, s[8].d, s[9].d)
#undef UR_CASE
    return NULL;
}
static int ur_index(const char *list, const char *name) {
    const size_t n = strlen(name); int index = 0;
    for (const char *at = list;;) {
        const char *end = strchr(at, ','); const size_t length = end == NULL ? strlen(at) : (size_t)(end - at);
        if (length == n && strncmp(at, name, n) == 0) { return index; }
        if (end == NULL) { return -1; }
        at = end + 1; ++index;
    }
}
/* Fill the slots of one call: nominal values in x, standard deviations in u, both in the letters' shape. */
static int ur_fill(const char *letters, const double *x, const double *u, UrSlot *slots) {
    size_t at = 0; size_t slot = 0; const size_t count = strlen(letters);
    for (int pass = 0; pass < 2; ++pass) {
        const double *source = pass == 0 ? x : u;
        for (size_t i = 0; i < count; ++i, ++slot) {
            const char l = letters[i]; const size_t size = l == 'M' ? 4 : 2;
            if (l == 'B') { slots[slot].d = source[at++]; continue; }
            for (size_t k = 0; k < size; ++k) { ur_cells[slot][k].xltype = xltypeNum; ur_cells[slot][k].val.num = source[at++]; }
            ur_ranges[slot] = (XLOPER12){.val.array={ur_cells[slot],1,(int32_t)size},.xltype=xltypeMulti};
            slots[slot].p = &ur_ranges[slot];
        }
        at = 0;
    }
    return 1;
}
static double ur_cell(const XLOPER12 *out, int row, int column) { return out->val.array.lparray[row * 3 + column].val.num; }
static int ur_note_empty(const XLOPER12 *out, int row) { const XLOPER12 *c = &out->val.array.lparray[row * 3 + 2]; return c->xltype == xltypeStr && c->val.str[0] == 0; }
static int ur_parse(char *line, char **field) {
    char *at = line; int n = 0;
    while (n < 4) { field[n++] = at; at = strchr(at, n < 4 ? '\t' : '\n'); if (at == NULL) { break; } *at++ = 0; }
    return n == 4;
}
static int ur_numbers(const char *text, double *values) {
    int n = 0; char *end = NULL;
    for (const char *p = text; *p != 0 && n < 16; ++n) { values[n] = strtod(p, &end); p = *end == ';' ? end + 1 : end; }
    return n;
}
/* One line of the table: call the _U function and compare std_dev with the gradient. Give 1 when the line is used. */
static int ur_row(HMODULE dll, char **field) {
    double x[16]; double g[16]; double u[16] = {0};
    const int nx = ur_numbers(field[2], x); const int ng = ur_numbers(field[3], g);
    int shape = -1;
    for (int i = 0; i < (int)(sizeof(ur_shapes) / sizeof(ur_shapes[0])); ++i) { if (strcmp(ur_shapes[i].name, field[0]) == 0) { shape = i; } }
    if (shape < 0) { return 0; }
    char symbol[96]; (void)snprintf(symbol, sizeof(symbol), "xll_u_%s", field[0]);
    void (*fn)(void) = (void (*)(void))GetProcAddress(dll, symbol);
    const int row = ur_index(ur_shapes[shape].outputs, field[1]);
    check(fn != NULL && row >= 0 && nx == ng);
    if (fn == NULL || row < 0 || nx != ng) { return 0; }
    double want = 0;
    for (int i = 0; i < nx; ++i) { u[i] = 1e-8 * (fabs(x[i]) + 1e-3); want += g[i] * g[i] * u[i] * u[i]; }
    want = sqrt(want);
    UrSlot slots[UR_SLOTS] = {{0, NULL}}; ur_fill(ur_shapes[shape].letters, x, u, slots);
    const XLOPER12 *out = ur_call(fn, ur_shapes[shape].letters, slots);
    const int ok = out != NULL && out->xltype == xltypeMulti && out->val.array.columns == 3 && row < out->val.array.rows;
    check(ok);
    if (!ok) { return 0; }
    check(fabs(ur_cell(out, row, 1) - want) <= 1e-9 * want + 1e-300);
    check(ur_note_empty(out, row)); return 1;
}
/* Exact input, refused std_dev and empty std_dev cells. */
static void ur_special(HMODULE dll) {
    typedef XLOPER12 *(WINAPI *GU)(double, double, double, double); typedef XLOPER12 *(WINAPI *DU)(XLOPER12 *, XLOPER12 *);
    GU measured = (GU)(void (*)(void))GetProcAddress(dll, "xll_u_g_parameter");
    DU determinant = (DU)(void (*)(void))GetProcAddress(dll, "xll_u_determinant");
    if (measured == NULL || determinant == NULL) { check(0); return; }
    /* g(1, 0.2) with std_dev 0 gives std_dev 0 and the plain value bits. */
    double value = 0; check(rm_paraxial_g_parameter(1, 0.2, &value, NULL) == 0);
    const XLOPER12 *exact = measured(1, 0.2, 0, 0);
    check(exact->xltype == xltypeMulti && same_bits(ur_cell(exact, 0, 0), value) && ur_cell(exact, 0, 1) == 0.0);
    /* A negative, infinite or NaN std_dev is an error. */
    error_is(measured(1, 0.2, -1, 0), xlerrNum); error_is(measured(1, 0.2, 0, INFINITY), xlerrNum); error_is(measured(1, 0.2, NAN, 0), xlerrNum);
    /* An empty standard deviation cell counts as 0. */
    XLOPER12 mc[4] = {{.val.num=1,.xltype=xltypeNum},{.val.num=0.2,.xltype=xltypeNum},{.val.num=-2,.xltype=xltypeNum},{.val.num=0.6,.xltype=xltypeNum}};
    XLOPER12 sc[4] = {{.xltype=xltypeNil},{.xltype=xltypeNil},{.xltype=xltypeNil},{.xltype=xltypeNil}};
    XLOPER12 mr = {.val.array={mc,2,2},.xltype=xltypeMulti}; XLOPER12 sr = {.val.array={sc,2,2},.xltype=xltypeMulti};
    const XLOPER12 *empty = determinant(&mr, &sr); check(empty->xltype == xltypeMulti && ur_cell(empty, 0, 1) == 0.0);
}
static void uncertain_check(HMODULE dll) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { (void)fprintf(stderr, "uncertain: reference table not found\n"); check(0); return; }
    static char line[4096]; unsigned rows_checked = 0; char *field[4];
    while (fgets(line, sizeof(line), file) != NULL) { if (ur_parse(line, field)) { rows_checked += (unsigned)ur_row(dll, field); } }
    (void)fclose(file);
    check(rows_checked >= 28);
    ur_special(dll);
}
