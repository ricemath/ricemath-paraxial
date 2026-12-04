/* Document check included by harness.c: the example block and the function list of docs/excel-xll.md. */
#include <stdlib.h>
#include "replay.c" // NOLINT(bugprone-suspicious-include): Share harness checks through the existing single translation unit.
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
static void docs_example(HMODULE dll, DocsLines *out_lines) {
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
    free(doc);
}
