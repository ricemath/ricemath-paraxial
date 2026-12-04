/* Excel entry points over the stateless C library. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_paraxial.h"
#include <stddef.h>
#include <stdint.h>
#include <string.h>
static ExcelCallback callback;
static _Thread_local XLOPER12 result, cells[7];
static int Excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback == NULL ? -1 : callback(fn, count, args, out);
}
static void text(XLOPER12 *out, XCHAR *buffer, const char *s) {
    size_t n = strlen(s); // NOLINT(misc-include-cleaner): stddef.h is included directly; MinGW size_t attribution is not recognized.
    if (n > 255) { n=255; }
    for (size_t i=0; i<n; ++i) { buffer[i+1] = (XCHAR)(unsigned char)s[i]; }
    buffer[0] = (XCHAR)n; out->xltype = xltypeStr; out->val.str = buffer;
}
static XLOPER12 *error(int code) { result.xltype=xltypeErr; result.val.err=code; return &result; }
static XLOPER12 *output(int32_t status, const double *values, int32_t count) {
    if (status != 0) { int32_t kind=rm_paraxial_error_kind(status); return error(kind == RM_PARAXIAL_INVALID_INPUT || kind == RM_PARAXIAL_NO_VALUE ? xlerrNum : xlerrValue); }
    if (count == 1) { result.xltype=xltypeNum; result.val.num=values[0]; return &result; }
    for (int32_t i=0; i<count && i<7; ++i) { cells[i].xltype=xltypeNum; cells[i].val.num=values[i]; }
    result.xltype=xltypeMulti; result.val.array.lparray=cells; result.val.array.rows=1; result.val.array.columns=count; return &result;
}
static int numbers(XLOPER12 *input, double *values, int32_t count) {
    XLOPER12 converted = {0}; XLOPER12 type = {.val.w=xltypeMulti,.xltype=xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || Excel12v(xlCoerce,&converted,2,args) != xlretSuccess) { return 0; }
    int ok = (converted.xltype & 0xfffU) == xltypeMulti && converted.val.array.lparray != NULL;
    if (ok) { int32_t rows=converted.val.array.rows; int32_t cols=converted.val.array.columns;
        ok = rows > 0 && cols > 0 && rows <= count && cols <= count && rows*cols == count;
    }
    if (ok) { for (int32_t i=0; i<count; ++i) {
        const XLOPER12 *cell=&converted.val.array.lparray[i];
        if (cell->xltype != xltypeNum) { ok=0; break; } values[i]=cell->val.num;
    } }
    XLOPER12 *release[] = {&converted}; (void)Excel12v(xlFree,NULL,1,release); return ok;
}
#define ARGS_QQ XLOPER12 *m, XLOPER12 *q
#define ARGS_QQBBB XLOPER12 *m, XLOPER12 *q, double wavelength, double index_in, double index_out
#define ARGS_QBB XLOPER12 *m, double index_in, double index_out
#define ARGS_BB double length, double curvature
#define CALL_QQ shape_qq(m,q)
#define CALL_QQBBB shape_qqbbb(m,q,wavelength,index_in,index_out)
#define CALL_QBB shape_qbb(m,index_in,index_out)
#define CALL_BB shape_bb(length,curvature)
static XLOPER12 *shape_qq(ARGS_QQ) {
    double a[4]; double b[2]; double values[2];
    if (!numbers(m,a,4) || !numbers(q,b,2)) { return error(xlerrValue); }
    rm_paraxial_ray_matrix matrix={a[0],a[1],a[2],a[3]}; rm_paraxial_complex input={b[0],b[1]}; rm_paraxial_complex out={0};
    int32_t status=rm_paraxial_transform_q(&matrix,&input,&out,NULL); values[0]=out.re; values[1]=out.im; return output(status,values,2);
}
static XLOPER12 *shape_qqbbb(ARGS_QQBBB) {
    double a[4]; double b[2]; double values[2];
    if (!numbers(m,a,4) || !numbers(q,b,2)) { return error(xlerrValue); }
    rm_paraxial_ray_matrix matrix={a[0],a[1],a[2],a[3]}; rm_paraxial_waist input={b[0],b[1]}; rm_paraxial_waist out={0};
    int32_t status=rm_paraxial_waist_after_system(&matrix,&input,wavelength,index_in,index_out,&out,NULL); values[0]=out.radius; values[1]=out.position; return output(status,values,2);
}
static XLOPER12 *shape_qbb(ARGS_QBB) {
    double a[4];
    if (!numbers(m,a,4)) { return error(xlerrValue); }
    rm_paraxial_ray_matrix matrix={a[0],a[1],a[2],a[3]}; rm_paraxial_cardinal_points_result out={0};
    int32_t status=rm_paraxial_cardinal_points(&matrix,index_in,index_out,&out,NULL);
    const double values[]={out.power,out.front_focal_point,out.back_focal_point,out.front_principal_point,out.back_principal_point,out.front_nodal_point,out.back_nodal_point}; return output(status,values,7);
}
static XLOPER12 *shape_bb(ARGS_BB) { double value=0; int32_t status=rm_paraxial_g_parameter(length,curvature,&value,NULL); return output(status,&value,1); }
#define UDF(c, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(ARGS_##shape); \
__declspec(dllexport) XLOPER12 *WINAPI xll_##c(ARGS_##shape) { return CALL_##shape; }
#include "udf_list.h"
#undef UDF
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
static int register_udf(XLOPER12 *module, const char *function, const char *type, const char *name, const char *help) {
    XCHAR buffers[9][256]; XLOPER12 fields[9]; XLOPER12 answer={0}; XLOPER12 *args[10]={module};
    const char *strings[]={function,type,name,"","1","ricemath paraxial","","",help};
    for (size_t i=0; i<9; ++i) {
        if (i == 4) { fields[i]=(XLOPER12){.val.num=1,.xltype=xltypeNum}; }
        else { text(&fields[i],buffers[i],strings[i]); }
        args[i+1]=&fields[i];
    }
    int ok=Excel12v(xlfRegister,&answer,10,args) == xlretSuccess && answer.xltype == xltypeNum;
    XLOPER12 *release[]={&answer}; (void)Excel12v(xlFree,NULL,1,release); return ok;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
    callback=(ExcelCallback)(void (*)(void))GetProcAddress(GetModuleHandleW(NULL),"MdCallBack12");
    XLOPER12 module={0};
    if (Excel12v(xlGetName,&module,0,NULL) != xlretSuccess) { return 0; }
    int ok=1;
#define UDF(c, id, shape, help) if (!register_udf(&module,"xll_" #c,TYPE_##shape,"PARAXIAL." #id,help)) { ok=0; }
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[]={&module}; (void)Excel12v(xlFree,NULL,1,release); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1.0) { return error(xlerrValue); }
    text(&result,name,"ricemath paraxial"); return &result;
}
