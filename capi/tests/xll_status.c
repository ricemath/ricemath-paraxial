/* XLL status decoder: each C status kind, unpositioned and positioned, maps to its cell error.
 * Includes the XLL source to reach its static decoder; built and run by tools/gate.sh under wine. */
#ifdef _WIN64
#include "../../excel-xll/src/xll.c"
#include <stdio.h>

static int failures;

static void expect_cell(int32_t status, int want) {
    const XLOPER12 *cell = output(status, NULL, 0);
    if (cell->xltype != xltypeErr || cell->val.err != want) {
        (void)printf("status %d: xltype %u err %d, want error %d\n", (int)status, (unsigned)cell->xltype, (int)cell->val.err, want);
        ++failures;
    }
}

int main(void) {
    static const int32_t positions[] = {0, 1, 2, 7};
    for (uint64_t i = 0; i < sizeof(positions) / sizeof(positions[0]); ++i) {
        int32_t shift = positions[i] * 256;
        /* docs/excel-xll.md: a domain error of the C function gives #NUM!. */
        expect_cell(RM_PARAXIAL_INVALID_INPUT + shift, xlerrNum);
        expect_cell(RM_PARAXIAL_NO_VALUE + shift, xlerrNum);
        /* Rare statuses are not a domain error: the decoder gives #VALUE!. */
        expect_cell(RM_PARAXIAL_NULL_POINTER + shift, xlerrValue);
        expect_cell(RM_PARAXIAL_PANIC + shift, xlerrValue);
        expect_cell(RM_PARAXIAL_UNKNOWN_ERROR + shift, xlerrValue);
    }
    const double value = 1.5;
    const XLOPER12 *ok = output(RM_PARAXIAL_OK, &value, 1);
    if (ok->xltype != xltypeNum || ok->val.num < value || ok->val.num > value) {
        (void)printf("status OK: xltype %u, want a number\n", (unsigned)ok->xltype);
        ++failures;
    }
    if (failures != 0) {
        (void)printf("xll status decoder: %d failures\n", failures);
        return 1;
    }
    (void)printf("xll status decoder: OK\n");
    return 0;
}
#else
/* The C lint step of the gate compiles every capi C file on the host; the XLL is Windows only. */
typedef int xll_status_needs_windows;
#endif
