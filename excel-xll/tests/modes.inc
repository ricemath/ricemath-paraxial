/* Replay of tests/data/modes.tsv through the five mode UDFs, included by harness.c.
   Each part must be within 256 eps scale of the oracle row (eps = 2^-52). */
#include <math.h>
#include <stdlib.h>
typedef XLOPER12 *(WINAPI *ModeFn8)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *ModeFn9)(double, double, double, double, double, double, double, double, double);
static int mode_part(const XLOPER12 *out, int part, double want, double bound) {
    double got;
    if (out == NULL) { return 0; }
    if (out->xltype == xltypeNum && part == 0) { got = out->val.num; }
    else if (out->xltype == xltypeMulti && out->val.array.columns == 2 && out->val.array.lparray != NULL && out->val.array.lparray[part].xltype == xltypeNum) { got = out->val.array.lparray[part].val.num; }
    else { return 0; }
    return fabs(got - want) <= bound;
}
static int mode_split(char *line, char **f) {
    char *cursor = line; uint64_t fields = 0;
    while (fields < 7) { f[fields++] = cursor; char *tab = strchr(cursor, '\t'); if (tab == NULL) { break; } *tab = 0; cursor = tab + 1; }
    return fields == 7;
}
static unsigned mode_id(const char *name) {
    static const char *const names[5] = {"hermite_gauss_amplitude", "hermite_gauss_intensity", "laguerre_gauss_amplitude", "laguerre_gauss_intensity", "elliptical_gauss_amplitude"};
    unsigned id = 5; for (unsigned k = 0; k < 5; ++k) { if (strcmp(name, names[k]) == 0) { id = k; } }
    return id;
}
/* Returns 1 when the row matches, 0 when it differs, -1 when the row cannot run. */
static int mode_row(HMODULE dll, char **f, unsigned id) {
    double a[9] = {0}; uint64_t n = 0; const char *token = strtok(f[1], ";");
    while (token != NULL && n < 9) { a[n++] = strtod(token, NULL); token = strtok(NULL, ";"); }
    char symbol[96]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", f[0]);
    void (*proc)(void) = (void (*)(void))GetProcAddress(dll, symbol);
    if (id == 5 || proc == NULL || n != (id == 4 ? 9U : 8U)) { return -1; }
    const XLOPER12 *out = id == 4 ? ((ModeFn9)proc)(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]) : ((ModeFn8)proc)(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
    double bound = 256.0 * 2.220446049250313e-16 * strtod(f[6], NULL);
    int ok = mode_part(out, 0, strtod(f[2], NULL), bound);
    if (id == 0 || id == 2 || id == 4) { ok = ok && mode_part(out, 1, strtod(f[3], NULL), bound); }
    return ok;
}
/* Checks one data line and updates the counters. */
static void mode_line(HMODULE dll, char *line, unsigned *seen, unsigned *rows, unsigned *diffs) {
    char *f[7];
    if (!mode_split(line, f)) { ++*diffs; return; }
    unsigned id = mode_id(f[0]);
    char saved[96]; (void)snprintf(saved, sizeof(saved), "%s", f[0]);
    int ok = mode_row(dll, f, id);
    if (ok < 0) { ++*diffs; return; }
    ++*rows; ++seen[id];
    if (ok == 0) { if (*diffs < 10) { (void)fprintf(stderr, "Modes difference: %s\n", saved); } ++*diffs; }
}
static unsigned mode_missing(const unsigned *seen) {
    unsigned missing = 0;
    for (unsigned k = 0; k < 5; ++k) { missing += (seen[k] == 0); }
    return missing;
}
static unsigned modes_replay(HMODULE dll, const char *folder) {
    char path[1024]; (void)snprintf(path, sizeof(path), "%s/../data/modes.tsv", folder);
    FILE *stream = fopen(path, "r"); if (stream == NULL) { (void)fprintf(stderr, "Missing modes file: %s\n", path); return 1; }
    unsigned seen[5] = {0}; unsigned rows = 0; unsigned diffs = 0; char line[4096];
    while (fgets(line, sizeof(line), stream) != NULL) {
        if (line[0] == '#' || line[0] == '\n' || line[0] == '\r') { continue; }
        line[strcspn(line, "\r\n")] = 0;
        mode_line(dll, line, seen, &rows, &diffs);
    }
    (void)fclose(stream);
    diffs += mode_missing(seen);
    (void)printf("XLL modes replay: %u rows, %u differences\n", rows, diffs); return diffs;
}
