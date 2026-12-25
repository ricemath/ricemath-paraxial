/* Registration and bitwise C parity checks for the Windows XLL. */
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <libloaderapi.h>
#include "ricemath_paraxial.h"
#include <stdint.h>
#include <stdio.h>
#include <string.h>
static unsigned failures, registered[54], registered_u[47], frees;
#define EXPECT_QQ "QQQ$"
#define EXPECT_QQBBB "QQQBBB$"
#define EXPECT_QBB "QQBB$"
#define EXPECT_BB "QBB$"
#define EXPECT_B_RAY_MATRIX "QB$"
#define EXPECT_BBB_RAY_MATRIX "QBBB$"
#define EXPECT_QQ_RAY_MATRIX "QQQ$"
#define EXPECT_QQ_RAY "QQQ$"
#define EXPECT_Q_DOUBLE "QQ$"
#define EXPECT_BBB_DOUBLE "QBBB$"
#define EXPECT_BB_DOUBLE "QBB$"
#define EXPECT_BBBB_WAIST "QBBBB$"
#define EXPECT_BBBBB_RAY_MATRIX "QBBBBB$"
#define EXPECT_BBBBB_DOUBLE "QBBBBB$"
#define EXPECT_BB_IMAGE "QBB$"
#define EXPECT_BBBQQ_SEIDEL_SUMS "QBBBQQ$"
#define EXPECT_BBBB_PAIR "QBBBB$"
#define EXPECT_Q_SYSTEM "QQ$"
#define EXPECT_BBBB_DOUBLE "QBBBB$"
#define EXPECT_BB_RAY_MATRIX "QBB$"
#define EXPECT_BBBQ_RAY "QBBBQ$"
#define EXPECT_BQ_RAY "QBQ$"
#define EXPECT_QB_SEIDEL_SUMS "QQB$"
#define EXPECT_BBBBBB_SEIDEL_SUMS "QBBBBBB$"
#define EXPECT_BBB_PAIR "QBBB$"
#define EXPECT_BBBBB_PAIR "QBBBBB$"
#define EXPECT_BBUU_DOUBLE "QBBBB$"
#define EXPECT_BBUS_DOUBLE "QBBBB$"
#define EXPECT_QU_RAY_MATRIX "QQB$"
#define EXPECT_QQ_OVERLAP "QQQ$"
#define EXPECT_Q_COMPLEX "QQ$"
#define EXPECT_QB_IMAGE "QQB$"
#define EXPECT_QQQQQ_SEIDEL_SUMS "QQQQQQ$"
#define EXPECT_UUBBBBBB_DOUBLE "QBBBBBBBB$"
#define EXPECT_UUBBBBBB_COMPLEX "QBBBBBBBB$"
#define EXPECT_USBBBBBB_DOUBLE "QBBBBBBBB$"
#define EXPECT_USBBBBBB_COMPLEX "QBBBBBBBB$"
#define EXPECT_BBBBBBBBB_COMPLEX "QBBBBBBBBB$"
static int coerce_failure, register_failure;
static void verify(int ok, int line) { if (!ok) { ++failures; (void)fprintf(stderr,"XLL check failed at line %d\n",line); } }
#define check(condition) verify((condition), __LINE__)
static int text_equal(const XLOPER12 *v, const char *s) {
    uint64_t n = strlen(s);
    if (v->xltype != xltypeStr || v->val.str == NULL || n != v->val.str[0]) { return 0; }
    for (uint64_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (XCHAR)(unsigned char)s[i]) { return 0; } }
    return 1;
}
static int registration(int count, XLOPER12 **args, XLOPER12 *out) {
        check(count == 10 && text_equal(args[6], "ricemath paraxial"));
        static const struct { const char *function; const char *type; const char *name; const char *help; } rows[]={
#define UDF(c, id, shape, help) {"xll_" #c, EXPECT_##shape, "PARAXIAL." #id, help},
#include "udf_list.h"
#undef UDF
        }; for (uint64_t i=0; i<sizeof(rows)/sizeof(rows[0]); ++i) { if (text_equal(args[1],rows[i].function)) { ++registered[i]; check(text_equal(args[2],rows[i].type) && text_equal(args[3],rows[i].name) && text_equal(args[9],rows[i].help)); } }
        static const struct { const char *function; const char *type; const char *name; const char *help; } urows[]={
#define UDFU(c, id, type, help) {"xll_u_" #c, type, "PARAXIAL." #id, help},
#include "udf_u_list.h"
#undef UDFU
        }; for (uint64_t i=0; i<sizeof(urows)/sizeof(urows[0]); ++i) { if (text_equal(args[1],urows[i].function)) { ++registered_u[i]; check(text_equal(args[2],urows[i].type) && text_equal(args[3],urows[i].name) && text_equal(args[9],urows[i].help)); } }
        out->xltype = register_failure ? xltypeErr : xltypeNum; out->val.num = 1.0; return xlretSuccess;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR name[] = {7, 't', 'e', 's', 't', '.', 'x', 'l'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = name; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce) { if (coerce_failure) { return 1; } check(count == 2 && args[1]->val.w == xltypeMulti); *out = *args[0]; return xlretSuccess; }
    if (fn == xlfRegister) { return registration(count,args,out); }
    check(0); return 1;
}
static int same_bits(double a, double b) {
    uint64_t x; uint64_t y; memcpy(&x,&a,sizeof(x)); memcpy(&y,&b,sizeof(y)); return x == y;
}
static void parity(const XLOPER12 *out, const double *expected, uint64_t n) {
    if (n == 1) { check(out->xltype == xltypeNum && same_bits(out->val.num,*expected)); return; }
    if (out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != (int32_t)n) { check(0); return; }
    for (uint64_t i = 0; i < n; ++i) { check(out->val.array.lparray[i].xltype == xltypeNum && same_bits(out->val.array.lparray[i].val.num,expected[i])); }
}
static void error_is(const XLOPER12 *out, int error) { check(out->xltype == xltypeErr && out->val.err == error); }
#include "docs.inc"
#include "uncertain.inc"
#include "modes.inc"
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibrary error %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    typedef XLOPER12 *(WINAPI *Info)(const XLOPER12 *);
    Lifecycle open = (Lifecycle)(void (*)(void))GetProcAddress(dll, "xlAutoOpen");
    Lifecycle close = (Lifecycle)(void (*)(void))GetProcAddress(dll, "xlAutoClose");
    Info info = (Info)(void (*)(void))GetProcAddress(dll, "xlAddInManagerInfo12");
    if (open == NULL || close == NULL || info == NULL) { return 1; }
    check(open() == 1);
    for (uint64_t i = 0; i < 54; ++i) { check(registered[i] == 1); }
    for (uint64_t i = 0; i < 47; ++i) { check(registered_u[i] == 1); }
    XLOPER12 cells[4] = {{.val.num=1,.xltype=xltypeNum},{.val.num=0.2,.xltype=xltypeNum},{.val.num=-2,.xltype=xltypeNum},{.val.num=0.6,.xltype=xltypeNum}};
    XLOPER12 m = {.val.array={cells,2,2},.xltype=xltypeMulti};
    XLOPER12 pair[2] = {{.val.num=0.1,.xltype=xltypeNum},{.val.num=0.3,.xltype=xltypeNum}};
    XLOPER12 q = {.val.array={pair,1,2},.xltype=xltypeMulti};
    rm_paraxial_ray_matrix matrix = {1,0.2,-2,0.6};
    typedef XLOPER12 *(WINAPI *Transform)(XLOPER12 *, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *Waist)(XLOPER12 *, XLOPER12 *, double, double, double);
    typedef XLOPER12 *(WINAPI *Cardinal)(XLOPER12 *, double, double);
    typedef XLOPER12 *(WINAPI *G)(double, double);
    Transform transform = (Transform)(void (*)(void))GetProcAddress(dll, "xll_transform_q");
    Waist waist = (Waist)(void (*)(void))GetProcAddress(dll, "xll_waist_after_system");
    Cardinal cardinal = (Cardinal)(void (*)(void))GetProcAddress(dll, "xll_cardinal_points");
    G g = (G)(void (*)(void))GetProcAddress(dll, "xll_g_parameter");
    if (transform == NULL || waist == NULL || cardinal == NULL || g == NULL) { return 1; }
    rm_paraxial_complex cin = {0.1,0.3}; rm_paraxial_complex cout; double values[7];
    check(rm_paraxial_transform_q(&matrix,&cin,&cout,NULL) == 0); values[0]=cout.re; values[1]=cout.im; parity(transform(&m,&q),values,2);
    XLOPER12 invalid_pair[2] = {{.val.num=0.1,.xltype=xltypeNum},{.val.num=-1,.xltype=xltypeNum}};
    XLOPER12 invalid_q = {.val.array={invalid_pair,1,2},.xltype=xltypeMulti};
    error_is(transform(&m,&invalid_q),xlerrNum);
    rm_paraxial_waist win = {0.1,0.3}; rm_paraxial_waist wout;
    check(rm_paraxial_waist_after_system(&matrix,&win,0.001,1,1,&wout,NULL) == 0); values[0]=wout.radius; values[1]=wout.position; parity(waist(&m,&q,0.001,1,1),values,2); error_is(waist(&m,&q,-1,1,1),xlerrNum);
    rm_paraxial_cardinal_points_result cp;
    check(rm_paraxial_cardinal_points(&matrix,1,1,&cp,NULL) == 0);
    values[0]=cp.power; values[1]=cp.front_focal_point; values[2]=cp.back_focal_point; values[3]=cp.front_principal_point; values[4]=cp.back_principal_point; values[5]=cp.front_nodal_point; values[6]=cp.back_nodal_point;
    parity(cardinal(&m,1,1),values,7); error_is(cardinal(&m,-1,1),xlerrNum);
    check(rm_paraxial_g_parameter(1,0.2,values,NULL) == 0); parity(g(1,0.2),values,1); error_is(g(-1,0.2),xlerrNum);
    cells[2].val.num=0; error_is(cardinal(&m,1,1),xlerrNum); cells[2].val.num=-2;
    m.val.array.columns=1; error_is(transform(&m,&q),xlerrValue); m.val.array.columns=2;
    XLOPER12 invalid_cells[4] = {{.xltype=xltypeStr},{.val.num=0.2,.xltype=xltypeNum},{.val.num=-2,.xltype=xltypeNum},{.val.num=0.6,.xltype=xltypeNum}};
    XLOPER12 invalid_m = {.val.array={invalid_cells,2,2},.xltype=xltypeMulti};
    error_is(transform(&invalid_m,&q),xlerrValue);
    coerce_failure=1; error_is(transform(&m,&q),xlerrValue); coerce_failure=0;
    XLOPER12 action = {.val.num=1,.xltype=xltypeNum}; check(text_equal(info(&action),"ricemath paraxial"));
    action.val.num=2; error_is(info(&action),xlerrValue);
    register_failure=1; check(open() == 0); check(close() == 1); check(frees > 0);
    failures += replay(dll,argv[2]);
    if (argc > 3) { failures += modes_replay(dll,argv[3]); }
    docs_check(dll);
    uncertain_check(dll);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL: 54 registrations, C bit parity, invalid inputs and coercion: %u failures\n",failures);
    return failures == 0 ? 0 : 1;
}
