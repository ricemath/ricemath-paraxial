/* Document check included by harness.c (.inc: not a separate unit): the example block and the function list of docs/excel-xll.md. */
#include <stdlib.h>
#include "replay.inc"
#define DOCS_PATH "docs/excel-xll.md"
#define DOCS_MARKER "<!-- expected output of the XLL harness example -->"
#define DOCS_FENCE "```text\n"
#define DOCS_LINES 4
#define DOCS_LINE_MAX 256
typedef struct { char text[DOCS_LINES][DOCS_LINE_MAX]; } DocsLines;
static void docs_format(const XLOPER12 *out, char *text, size_t size) {
    size_t used = 0;
    text[0] = '\0';
    if (out == NULL) { (void)snprintf(text, size, "null"); return; }
    if (out->xltype == xltypeErr) { (void)snprintf(text, size, "%s", out->val.err == xlerrNum ? "#NUM!" : "#VALUE!"); return; }
    if (out->xltype == xltypeNum) { (void)snprintf(text, size, "%.12g", out->val.num); return; }
    if (out->xltype != xltypeMulti) { (void)snprintf(text, size, "unexpected type"); return; }
    used += (size_t)snprintf(text, size, "{");
    const int32_t n = out->val.array.columns;
    for (int32_t i = 0; i < n && used < size; ++i) {
        const XLOPER12 *cell = &out->val.array.lparray[i];
        used += (size_t)snprintf(text + used, size - used, "%s%.12g", i == 0 ? "" : ", ", cell->val.num);
    }
    if (used < size) { (void)snprintf(text + used, size - used, "}"); }
}
static char *docs_read(void) {
    FILE *file = fopen(DOCS_PATH, "rb");
    if (file == NULL) { return NULL; }
    if (fseek(file, 0, SEEK_END) != 0) { (void)fclose(file); return NULL; }
    const long size = ftell(file);
    if (size < 0 || fseek(file, 0, SEEK_SET) != 0) { (void)fclose(file); return NULL; }
    char *buffer = malloc((size_t)size + 1);
    if (buffer == NULL) { (void)fclose(file); return NULL; }
    const size_t got = fread(buffer, 1, (size_t)size, file);
    buffer[got] = '\0';
    (void)fclose(file);
    return buffer;
}
static void docs_example(HMODULE dll, DocsLines *lines) {
    typedef XLOPER12 *(WINAPI *F1)(double);
    typedef XLOPER12 *(WINAPI *F2)(double, double);
    typedef XLOPER12 *(WINAPI *F3)(double, double, double);
    F1 thin = (F1)(void (*)(void))GetProcAddress(dll, "xll_thin_lens");
    F2 gee = (F2)(void (*)(void))GetProcAddress(dll, "xll_g_parameter");
    F3 range = (F3)(void (*)(void))GetProcAddress(dll, "xll_rayleigh_range");
    if (thin == NULL || gee == NULL || range == NULL) { check(0); return; }
    char value[DOCS_LINE_MAX - 64];
    docs_format(thin(0.1), value, sizeof(value));
    (void)snprintf(lines->text[0], DOCS_LINE_MAX, "=PARAXIAL.THIN_LENS(0.1) -> %s", value);
    docs_format(gee(0.5, 2.0), value, sizeof(value));
    (void)snprintf(lines->text[1], DOCS_LINE_MAX, "=PARAXIAL.G_PARAMETER(0.5, 2) -> %s", value);
    docs_format(range(0.001, 1.064e-6, 1.0), value, sizeof(value));
    (void)snprintf(lines->text[2], DOCS_LINE_MAX, "=PARAXIAL.RAYLEIGH_RANGE(0.001, 1.064e-06, 1) -> %s", value);
    docs_format(range(-0.001, 1.064e-6, 1.0), value, sizeof(value));
    (void)snprintf(lines->text[3], DOCS_LINE_MAX, "=PARAXIAL.RAYLEIGH_RANGE(-0.001, 1.064e-06, 1) -> %s", value);
}
static void docs_compare(const char *doc, const DocsLines *lines) {
    const char *at = strstr(doc, DOCS_MARKER);
    if (at != NULL) { at = strstr(at, DOCS_FENCE); }
    if (at == NULL) { (void)fprintf(stderr, "docs: example block missing in %s\n", DOCS_PATH); check(0); return; }
    at += strlen(DOCS_FENCE);
    for (unsigned i = 0; i < DOCS_LINES; ++i) {
        const char *end = strchr(at, '\n');
        const size_t length = end == NULL ? strlen(at) : (size_t)(end - at);
        if (length != strlen(lines->text[i]) || strncmp(at, lines->text[i], length) != 0) {
            (void)fprintf(stderr, "docs: line %u differs\n  document: %.*s\n  harness:  %s\n", i + 1, (int)length, at, lines->text[i]);
            check(0);
            return;
        }
        if (end == NULL) { (void)fprintf(stderr, "docs: block ends early\n"); check(0); return; }
        at = end + 1;
    }
    if (strncmp(at, "```", 3) != 0) { (void)fprintf(stderr, "docs: block has more lines than the harness prints\n"); check(0); }
}
#define EX_MARKER "<!-- xll-example -->"
#define EX_SLOTS 9
#define EX_CELLS 256
typedef struct { double d; XLOPER12 *p; } ExSlot;
static XLOPER12 ex_ranges[EX_SLOTS];
static XLOPER12 ex_cells[EX_SLOTS][EX_CELLS];
static XLOPER12 *ex_dispatch(void (*fn)(void), const char *pat, const ExSlot *s) {
#define EX_CASE(name, sig, ...) if (strcmp(pat, name) == 0) { typedef XLOPER12 *(WINAPI *Fn) sig; return ((Fn)fn)(__VA_ARGS__); }
    EX_CASE("Q", (XLOPER12 *), s[0].p)
    EX_CASE("B", (double), s[0].d)
    EX_CASE("QQ", (XLOPER12 *, XLOPER12 *), s[0].p, s[1].p)
    EX_CASE("BB", (double, double), s[0].d, s[1].d)
    EX_CASE("QB", (XLOPER12 *, double), s[0].p, s[1].d)
    EX_CASE("BQ", (double, XLOPER12 *), s[0].d, s[1].p)
    EX_CASE("BBB", (double, double, double), s[0].d, s[1].d, s[2].d)
    EX_CASE("QBB", (XLOPER12 *, double, double), s[0].p, s[1].d, s[2].d)
    EX_CASE("BBBB", (double, double, double, double), s[0].d, s[1].d, s[2].d, s[3].d)
    EX_CASE("BBBQ", (double, double, double, XLOPER12 *), s[0].d, s[1].d, s[2].d, s[3].p)
    EX_CASE("BBBBB", (double, double, double, double, double), s[0].d, s[1].d, s[2].d, s[3].d, s[4].d)
    EX_CASE("BBBBBB", (double, double, double, double, double, double), s[0].d, s[1].d, s[2].d, s[3].d, s[4].d, s[5].d)
    EX_CASE("BBBBBBBB", (double, double, double, double, double, double, double, double), s[0].d, s[1].d, s[2].d, s[3].d, s[4].d, s[5].d, s[6].d, s[7].d)
    EX_CASE("BBBBBBBBB", (double, double, double, double, double, double, double, double, double), s[0].d, s[1].d, s[2].d, s[3].d, s[4].d, s[5].d, s[6].d, s[7].d, s[8].d)
    EX_CASE("QQQQQ", (XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *), s[0].p, s[1].p, s[2].p, s[3].p, s[4].p)
    EX_CASE("QQBBB", (XLOPER12 *, XLOPER12 *, double, double, double), s[0].p, s[1].p, s[2].d, s[3].d, s[4].d)
    EX_CASE("BBBQQ", (double, double, double, XLOPER12 *, XLOPER12 *), s[0].d, s[1].d, s[2].d, s[3].p, s[4].p)
#undef EX_CASE
    return NULL;
}
/* Read one argument at *at: a number or a range {a, b; c, d}. Give 0 on a fault. */
static int ex_argument(const char **at, unsigned slot, ExSlot *out) {
    char *end = NULL;
    while (**at == ' ') { ++*at; }
    if (**at != '{') { out->d = strtod(*at, &end); *at = end; return end != NULL; }
    ++*at;
    int32_t count = 0;
    int32_t rows = 1;
    for (;;) {
        const double v = strtod(*at, &end);
        if (end == *at || count >= EX_CELLS) { return 0; }
        ex_cells[slot][count].xltype = xltypeNum;
        ex_cells[slot][count].val.num = v;
        ++count;
        *at = end;
        while (**at == ' ') { ++*at; }
        if (**at == ';') { ++rows; }
        if (**at == '}') { ++*at; break; }
        if (**at != ',' && **at != ';') { return 0; }
        ++*at;
    }
    ex_ranges[slot].xltype = xltypeMulti;
    ex_ranges[slot].val.array.lparray = ex_cells[slot];
    ex_ranges[slot].val.array.rows = rows;
    ex_ranges[slot].val.array.columns = count / rows;
    out->p = &ex_ranges[slot];
    return 1;
}
/* Parse the arguments and call one exported worksheet function. */
static XLOPER12 *ex_call(HMODULE dll, const char *name, const char *type, const char *at) {
    char pat[EX_SLOTS + 1] = {0};
    size_t n = 0;
    for (const char *t = type + 1; *t != '$' && n < EX_SLOTS; ++t) { pat[n++] = *t; }
    ExSlot slots[EX_SLOTS] = {{0.0, NULL}};
    for (size_t i = 0; i < n; ++i) {
        if (!ex_argument(&at, (unsigned)i, &slots[i])) { check(0); return NULL; }
        while (*at == ' ') { ++at; }
        if (*at == ',') { ++at; }
    }
    void (*fn)(void) = (void (*)(void))GetProcAddress(dll, name);
    return fn == NULL ? NULL : ex_dispatch(fn, pat, slots);
}
/* Run one example line `=PARAXIAL.ID(args) -> result` and compare. Mark the id in seen. */
static void ex_line(HMODULE dll, const char *line, size_t length, unsigned char *seen) {
    char text[512];
    if (length >= sizeof(text)) { check(0); return; }
    memcpy(text, line, length);
    text[length] = '\0';
    char *arrow = strstr(text, ") -> ");
    char *open = strchr(text, '(');
    if (strncmp(text, "=PARAXIAL.", 10) != 0 || arrow == NULL || open == NULL) { (void)fprintf(stderr, "docs: bad example line: %s\n", text); check(0); return; }
    *open = '\0';
    *arrow = '\0';
    static const struct { const char *id; const char *fn; const char *type; } udfs[] = {
#define UDF(c, id, shape, help) {#id, "xll_" #c, EXPECT_##shape},
#include "udf_list.h"
#undef UDF
    };
    for (size_t k = 0; k < sizeof(udfs) / sizeof(udfs[0]); ++k) {
        if (strcmp(text + 10, udfs[k].id) != 0) { continue; }
        const XLOPER12 *out = ex_call(dll, udfs[k].fn, udfs[k].type, open + 1);
        char value[200];
        docs_format(out, value, sizeof(value));
        if (strcmp(value, arrow + 5) != 0) { (void)fprintf(stderr, "docs: example differs\n  document: %.*s\n  harness:  %s\n", (int)length, line, value); check(0); }
        seen[k] = 1;
        return;
    }
    (void)fprintf(stderr, "docs: unknown id in example: %s\n", text);
    check(0);
}
/* Run every example block that follows an xll-example marker; each id needs one example. */
static void docs_examples(HMODULE dll, const char *doc) {
    unsigned char seen[64] = {0};
    unsigned blocks = 0;
    const char *at = doc;
    while ((at = strstr(at, EX_MARKER)) != NULL) {
        at = strstr(at, DOCS_FENCE);
        if (at == NULL) { break; }
        at += strlen(DOCS_FENCE);
        ++blocks;
        while (strncmp(at, "```", 3) != 0 && *at != '\0') {
            const char *end = strchr(at, '\n');
            const size_t length = end == NULL ? strlen(at) : (size_t)(end - at);
            ex_line(dll, at, length, seen);
            at += length + (end == NULL ? 0 : 1);
        }
    }
    check(blocks > 0);
    static const char *const ids[] = {
#define UDF(c, id, shape, help) "PARAXIAL." #id,
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(ids) / sizeof(ids[0]); ++i) {
        if (!seen[i]) { (void)fprintf(stderr, "docs: no example for %s\n", ids[i]); check(0); }
    }
}
static void docs_check(HMODULE dll) {
    char *doc = docs_read();
    if (doc == NULL) { (void)fprintf(stderr, "docs: cannot read %s\n", DOCS_PATH); check(0); return; }
    DocsLines lines;
    docs_example(dll, &lines);
    docs_compare(doc, &lines);
    static const char *const ids[] = {
#define UDF(c, id, shape, help) "PARAXIAL." #id,
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(ids) / sizeof(ids[0]); ++i) {
        if (strstr(doc, ids[i]) == NULL) { (void)fprintf(stderr, "docs: id %s is not named in %s\n", ids[i], DOCS_PATH); check(0); }
    }
    docs_examples(dll, doc);
    free(doc);
}
