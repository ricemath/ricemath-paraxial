/* Excel entry points over the stateless C library. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_paraxial.h"
#include "ricemath_paraxial_uncertain.h"
#include <stdint.h>
#include <string.h>
static ExcelCallback callback;
static _Thread_local XLOPER12 result, cells[7];
static int Excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback == NULL ? -1 : callback(fn, count, args, out);
}
static void text(XLOPER12 *out, XCHAR *buffer, const char *s) {
    uint64_t n = strlen(s);
    if (n > 255) { n=255; }
    for (uint64_t i=0; i<n; ++i) { buffer[i+1] = (XCHAR)(unsigned char)s[i]; }
    buffer[0] = (XCHAR)n; out->xltype = xltypeStr; out->val.str = buffer;
}
static XLOPER12 *error(int code) { result.xltype=xltypeErr; result.val.err=code; return &result; }
static XLOPER12 *output(int32_t status, const double *values, int32_t count) {
    if (status != 0) { int32_t kind=rm_paraxial_error_kind(status); return error(kind == RM_PARAXIAL_INVALID_INPUT || kind == RM_PARAXIAL_NO_VALUE ? xlerrNum : xlerrValue); }
    if (count == 1) { result.xltype=xltypeNum; result.val.num=values[0]; return &result; }
    for (int32_t i=0; i<count && i<7; ++i) { cells[i].xltype=xltypeNum; cells[i].val.num=values[i]; }
    result.xltype=xltypeMulti; result.val.array.lparray=cells; result.val.array.rows=1; result.val.array.columns=count; return &result;
}
static int dimensions(const XLOPER12 *converted, int32_t *count, int slice) {
    if ((converted->xltype & 0xfffU) != xltypeMulti || converted->val.array.lparray == NULL) { return 0; }
    int32_t rows=converted->val.array.rows; int32_t cols=converted->val.array.columns;
    if (slice && cols == 4 && rows > 64) { return -1; }
    if (rows < 0 || cols <= 0 || rows > *count || cols > *count) { return 0; }
    if (slice ? cols != 4 : rows*cols != *count) { return 0; }
    *count=rows*cols; return 1;
}
static int read_cells(XLOPER12 *input, double *values, int32_t *count, int slice, int nil_is_zero) {
    XLOPER12 converted = {0}; XLOPER12 type = {.val.w=xltypeMulti,.xltype=xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || Excel12v(xlCoerce,&converted,2,args) != xlretSuccess) { return 0; }
    int ok=dimensions(&converted,count,slice);
    if (ok == 1) { for (int32_t i=0; i<*count; ++i) {
        const XLOPER12 *cell=&converted.val.array.lparray[i];
        if (nil_is_zero && cell->xltype == xltypeNil) { values[i]=0; continue; }
        if (cell->xltype != xltypeNum) { ok=0; break; } values[i]=cell->val.num;
    } }
    XLOPER12 *release[] = {&converted}; (void)Excel12v(xlFree,NULL,1,release); return ok;
}
static int read_numbers(XLOPER12 *input, double *values, int32_t *count, int slice) { return read_cells(input,values,count,slice,0); }
static int numbers(XLOPER12 *input, double *values, int32_t count) { return read_numbers(input,values,&count,0); }
/* The _U functions: values and standard deviations from cells; an empty standard deviation cell is 0. */
typedef struct { double v[16]; double s[16]; int32_t n; } UIn;
static void u_scalar(UIn *in, double value, double deviation) { in->v[in->n]=value; in->s[in->n]=deviation; ++in->n; }
static int u_cells(XLOPER12 *x, XLOPER12 *sd, int32_t count, UIn *in) {
    int32_t a=count; int32_t b=count;
    if (!read_cells(x,in->v+in->n,&a,0,0) || !read_cells(sd,in->s+in->n,&b,0,1)) { return 0; }
    in->n+=count; return 1;
}
static XLOPER12 *u_result(int32_t status, const rm_measured_out *out, int32_t count) {
    static _Thread_local XCHAR notes[7][256]; static _Thread_local XLOPER12 grid[21];
    if (status != 0) { return output(status,NULL,0); }
    for (uint64_t i=0; i<(uint64_t)count && i<7; ++i) {
        XLOPER12 *row=&grid[3*i]; const int32_t note=out[i].note;
        if ((note & 255) == RM_PARAXIAL_NOTE_UNAVAILABLE) {
            row[0].xltype=xltypeErr; row[0].val.err=xlerrNA; row[1].xltype=xltypeErr; row[1].val.err=xlerrNA;
        } else {
            row[0].xltype=xltypeNum; row[0].val.num=out[i].value; row[1].xltype=xltypeNum; row[1].val.num=out[i].std_dev;
        }
        text(&row[2],notes[i],note == 0 ? "" : rm_paraxial_note_text(note));
    }
    result.xltype=xltypeMulti; result.val.array.lparray=grid; result.val.array.rows=count; result.val.array.columns=3; return &result;
}
#define ARGS_QQ XLOPER12 *m, XLOPER12 *q
#define ARGS_QQBBB XLOPER12 *m, XLOPER12 *q, double wavelength, double index_in, double index_out
#define ARGS_QBB XLOPER12 *m, double index_in, double index_out
#define ARGS_BB double length, double curvature
#define CALL_QQ(c) shape_qq(m,q)
#define CALL_QQBBB(c) shape_qqbbb(m,q,wavelength,index_in,index_out)
#define CALL_QBB(c) shape_qbb(m,index_in,index_out)
#define CALL_BB(c) shape_bb(length,curvature)
static XLOPER12 *shape_qq(ARGS_QQ) {
    double a[4]; double b[2]; double values[2];
    if (!numbers(m,a,4) || !numbers(q,b,2)) { return error(xlerrValue); }
    rm_paraxial_ray_matrix matrix={a[0],a[1],a[2],a[3]}; rm_paraxial_complex input={b[0],b[1]}; rm_paraxial_complex out={0};
    int32_t status=rm_paraxial_transform_q(&matrix,&input,&out,NULL); values[0]=out.re; values[1]=out.im; return output(status,values,2); }
static XLOPER12 *shape_qqbbb(ARGS_QQBBB) {
    double a[4]; double b[2]; double values[2];
    if (!numbers(m,a,4) || !numbers(q,b,2)) { return error(xlerrValue); }
    rm_paraxial_ray_matrix matrix={a[0],a[1],a[2],a[3]}; rm_paraxial_waist input={b[0],b[1]}; rm_paraxial_waist out={0};
    int32_t status=rm_paraxial_waist_after_system(&matrix,&input,wavelength,index_in,index_out,&out,NULL); values[0]=out.radius; values[1]=out.position; return output(status,values,2); }
static XLOPER12 *shape_qbb(ARGS_QBB) {
    double a[4];
    if (!numbers(m,a,4)) { return error(xlerrValue); }
    rm_paraxial_ray_matrix matrix={a[0],a[1],a[2],a[3]}; rm_paraxial_cardinal_points_result out={0};
    int32_t status=rm_paraxial_cardinal_points(&matrix,index_in,index_out,&out,NULL);
    const double values[]={out.power,out.front_focal_point,out.back_focal_point,out.front_principal_point,out.back_principal_point,out.front_nodal_point,out.back_nodal_point}; return output(status,values,7); }
static XLOPER12 *shape_bb(ARGS_BB) { double value=0; int32_t status=rm_paraxial_g_parameter(length,curvature,&value,NULL); return output(status,&value,1); }
#define TYPE_B_RAY_MATRIX "QB$"
#define ARGS_B_RAY_MATRIX double x0
#define CALL_B_RAY_MATRIX(c) shape_B_RAY_MATRIX(rm_paraxial_##c,x0)
static XLOPER12 *shape_B_RAY_MATRIX(int32_t (*fn)(double, rm_paraxial_ray_matrix *, rm_paraxial_error_detail *), ARGS_B_RAY_MATRIX) {
    rm_paraxial_ray_matrix out={0}; double values[4]; int32_t status=fn(x0,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,4); }
#define TYPE_BBB_RAY_MATRIX "QBBB$"
#define ARGS_BBB_RAY_MATRIX double x0, double x1, double x2
#define CALL_BBB_RAY_MATRIX(c) shape_BBB_RAY_MATRIX(rm_paraxial_##c,x0,x1,x2)
static XLOPER12 *shape_BBB_RAY_MATRIX(int32_t (*fn)(double, double, double, rm_paraxial_ray_matrix *, rm_paraxial_error_detail *), ARGS_BBB_RAY_MATRIX) {
    rm_paraxial_ray_matrix out={0}; double values[4]; int32_t status=fn(x0,x1,x2,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,4); }
#define TYPE_QQ_RAY_MATRIX "QQQ$"
#define ARGS_QQ_RAY_MATRIX XLOPER12 * x0, XLOPER12 * x1
#define CALL_QQ_RAY_MATRIX(c) shape_QQ_RAY_MATRIX(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_QQ_RAY_MATRIX(int32_t (*fn)(const rm_paraxial_ray_matrix *, const rm_paraxial_ray_matrix *, rm_paraxial_ray_matrix *, rm_paraxial_error_detail *), ARGS_QQ_RAY_MATRIX) {
    double a0[4]; rm_paraxial_ray_matrix input0; if (!numbers(x0,a0,4)) { return error(xlerrValue); } memcpy(&input0,a0,sizeof(input0));
    double a1[4]; rm_paraxial_ray_matrix input1; if (!numbers(x1,a1,4)) { return error(xlerrValue); } memcpy(&input1,a1,sizeof(input1));
    rm_paraxial_ray_matrix out={0}; double values[4]; int32_t status=fn(&input0,&input1,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,4); }
#define TYPE_QQ_RAY "QQQ$"
#define ARGS_QQ_RAY XLOPER12 * x0, XLOPER12 * x1
#define CALL_QQ_RAY(c) shape_QQ_RAY(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_QQ_RAY(int32_t (*fn)(const rm_paraxial_ray_matrix *, const rm_paraxial_ray *, rm_paraxial_ray *, rm_paraxial_error_detail *), ARGS_QQ_RAY) {
    double a0[4]; rm_paraxial_ray_matrix input0; if (!numbers(x0,a0,4)) { return error(xlerrValue); } memcpy(&input0,a0,sizeof(input0));
    double a1[2]; rm_paraxial_ray input1; if (!numbers(x1,a1,2)) { return error(xlerrValue); } memcpy(&input1,a1,sizeof(input1));
    rm_paraxial_ray out={0}; double values[2]; int32_t status=fn(&input0,&input1,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_Q_DOUBLE "QQ$"
#define ARGS_Q_DOUBLE XLOPER12 * x0
#define CALL_Q_DOUBLE(c) shape_Q_DOUBLE(rm_paraxial_##c,x0)
static XLOPER12 *shape_Q_DOUBLE(int32_t (*fn)(const rm_paraxial_ray_matrix *, double *, rm_paraxial_error_detail *), ARGS_Q_DOUBLE) {
    double a0[4]; rm_paraxial_ray_matrix input0; if (!numbers(x0,a0,4)) { return error(xlerrValue); } memcpy(&input0,a0,sizeof(input0));
    double out={0}; double values[1]; int32_t status=fn(&input0,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,1); }
#define TYPE_BBB_DOUBLE "QBBB$"
#define ARGS_BBB_DOUBLE double x0, double x1, double x2
#define CALL_BBB_DOUBLE(c) shape_BBB_DOUBLE(rm_paraxial_##c,x0,x1,x2)
static XLOPER12 *shape_BBB_DOUBLE(int32_t (*fn)(double, double, double, double *, rm_paraxial_error_detail *), ARGS_BBB_DOUBLE) {
    double out={0}; double values[1]; int32_t status=fn(x0,x1,x2,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,1); }
#define TYPE_BB_DOUBLE "QBB$"
#define ARGS_BB_DOUBLE double x0, double x1
#define CALL_BB_DOUBLE(c) shape_BB_DOUBLE(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_BB_DOUBLE(int32_t (*fn)(double, double, double *, rm_paraxial_error_detail *), ARGS_BB_DOUBLE) {
    double out={0}; double values[1]; int32_t status=fn(x0,x1,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,1); }
#define TYPE_BBBB_WAIST "QBBBB$"
#define ARGS_BBBB_WAIST double x0, double x1, double x2, double x3
#define CALL_BBBB_WAIST(c) shape_BBBB_WAIST(rm_paraxial_##c,x0,x1,x2,x3)
static XLOPER12 *shape_BBBB_WAIST(int32_t (*fn)(double, double, double, double, rm_paraxial_waist *, rm_paraxial_error_detail *), ARGS_BBBB_WAIST) {
    rm_paraxial_waist out={0}; double values[2]; int32_t status=fn(x0,x1,x2,x3,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_BBBBB_RAY_MATRIX "QBBBBB$"
#define ARGS_BBBBB_RAY_MATRIX double x0, double x1, double x2, double x3, double x4
#define CALL_BBBBB_RAY_MATRIX(c) shape_BBBBB_RAY_MATRIX(rm_paraxial_##c,x0,x1,x2,x3,x4)
static XLOPER12 *shape_BBBBB_RAY_MATRIX(int32_t (*fn)(double, double, double, double, double, rm_paraxial_ray_matrix *, rm_paraxial_error_detail *), ARGS_BBBBB_RAY_MATRIX) {
    rm_paraxial_ray_matrix out={0}; double values[4]; int32_t status=fn(x0,x1,x2,x3,x4,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,4); }
#define TYPE_BBBBB_DOUBLE "QBBBBB$"
#define ARGS_BBBBB_DOUBLE double x0, double x1, double x2, double x3, double x4
#define CALL_BBBBB_DOUBLE(c) shape_BBBBB_DOUBLE(rm_paraxial_##c,x0,x1,x2,x3,x4)
static XLOPER12 *shape_BBBBB_DOUBLE(int32_t (*fn)(double, double, double, double, double, double *, rm_paraxial_error_detail *), ARGS_BBBBB_DOUBLE) {
    double out={0}; double values[1]; int32_t status=fn(x0,x1,x2,x3,x4,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,1); }
#define TYPE_BB_IMAGE "QBB$"
#define ARGS_BB_IMAGE double x0, double x1
#define CALL_BB_IMAGE(c) shape_BB_IMAGE(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_BB_IMAGE(int32_t (*fn)(double, double, rm_paraxial_image *, rm_paraxial_error_detail *), ARGS_BB_IMAGE) {
    rm_paraxial_image out={0}; double values[2]; int32_t status=fn(x0,x1,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_BBBQQ_SEIDEL_SUMS "QBBBQQ$"
#define ARGS_BBBQQ_SEIDEL_SUMS double x0, double x1, double x2, XLOPER12 * x3, XLOPER12 * x4
#define CALL_BBBQQ_SEIDEL_SUMS(c) shape_BBBQQ_SEIDEL_SUMS(rm_paraxial_##c,x0,x1,x2,x3,x4)
static XLOPER12 *shape_BBBQQ_SEIDEL_SUMS(int32_t (*fn)(double, double, double, const rm_paraxial_ray *, const rm_paraxial_ray *, rm_paraxial_seidel_sums *, rm_paraxial_error_detail *), ARGS_BBBQQ_SEIDEL_SUMS) {
    double a3[2]; rm_paraxial_ray input3; if (!numbers(x3,a3,2)) { return error(xlerrValue); } memcpy(&input3,a3,sizeof(input3));
    double a4[2]; rm_paraxial_ray input4; if (!numbers(x4,a4,2)) { return error(xlerrValue); } memcpy(&input4,a4,sizeof(input4));
    rm_paraxial_seidel_sums out={0}; double values[5]; int32_t status=fn(x0,x1,x2,&input3,&input4,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,5); }
#define TYPE_BBBB_PAIR "QBBBB$"
#define ARGS_BBBB_PAIR double x0, double x1, double x2, double x3
#define CALL_BBBB_PAIR(c) shape_BBBB_PAIR(rm_paraxial_##c,x0,x1,x2,x3)
static XLOPER12 *shape_BBBB_PAIR(int32_t (*fn)(double, double, double, double, double *, double *, rm_paraxial_error_detail *), ARGS_BBBB_PAIR) {
    double out[2]={0}; double values[2]; int32_t status=fn(x0,x1,x2,x3,out,out+1,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_Q_SYSTEM "QQ$"
#define ARGS_Q_SYSTEM XLOPER12 * x0
#define CALL_Q_SYSTEM(c) shape_Q_SYSTEM(rm_paraxial_##c,x0)
static XLOPER12 *shape_Q_SYSTEM(int32_t (*fn)(const rm_paraxial_ray_matrix *, uint64_t, rm_paraxial_ray_matrix *, rm_paraxial_error_detail *), ARGS_Q_SYSTEM) {
    double a[256]; int32_t count=256; rm_paraxial_ray_matrix input[64];
    int ok=read_numbers(x0,a,&count,1); if (ok != 1) { return error(ok < 0 ? xlerrNum : xlerrValue); }
    memcpy(input,a,(uint64_t)count*sizeof(double));
    rm_paraxial_ray_matrix out={0}; double values[4]; int32_t status=fn(input,(uint64_t)count/4,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,4); }
#define TYPE_BBBB_DOUBLE "QBBBB$"
#define ARGS_BBBB_DOUBLE double x0, double x1, double x2, double x3
#define CALL_BBBB_DOUBLE(c) shape_BBBB_DOUBLE(rm_paraxial_##c,x0,x1,x2,x3)
static XLOPER12 *shape_BBBB_DOUBLE(int32_t (*fn)(double, double, double, double, double *, rm_paraxial_error_detail *), ARGS_BBBB_DOUBLE) {
    double out={0}; double values[1]; int32_t status=fn(x0,x1,x2,x3,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,1); }
#define TYPE_BB_RAY_MATRIX "QBB$"
#define ARGS_BB_RAY_MATRIX double x0, double x1
#define CALL_BB_RAY_MATRIX(c) shape_BB_RAY_MATRIX(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_BB_RAY_MATRIX(int32_t (*fn)(double, double, rm_paraxial_ray_matrix *, rm_paraxial_error_detail *), ARGS_BB_RAY_MATRIX) {
    rm_paraxial_ray_matrix out={0}; double values[4]; int32_t status=fn(x0,x1,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,4); }
#define TYPE_BBBQ_RAY "QBBBQ$"
#define ARGS_BBBQ_RAY double x0, double x1, double x2, XLOPER12 * x3
#define CALL_BBBQ_RAY(c) shape_BBBQ_RAY(rm_paraxial_##c,x0,x1,x2,x3)
static XLOPER12 *shape_BBBQ_RAY(int32_t (*fn)(double, double, double, const rm_paraxial_ray *, rm_paraxial_ray *, rm_paraxial_error_detail *), ARGS_BBBQ_RAY) {
    double a3[2]; rm_paraxial_ray input3; if (!numbers(x3,a3,2)) { return error(xlerrValue); } memcpy(&input3,a3,sizeof(input3));
    rm_paraxial_ray out={0}; double values[2]; int32_t status=fn(x0,x1,x2,&input3,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_BQ_RAY "QBQ$"
#define ARGS_BQ_RAY double x0, XLOPER12 * x1
#define CALL_BQ_RAY(c) shape_BQ_RAY(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_BQ_RAY(int32_t (*fn)(double, const rm_paraxial_ray *, rm_paraxial_ray *, rm_paraxial_error_detail *), ARGS_BQ_RAY) {
    double a1[2]; rm_paraxial_ray input1; if (!numbers(x1,a1,2)) { return error(xlerrValue); } memcpy(&input1,a1,sizeof(input1));
    rm_paraxial_ray out={0}; double values[2]; int32_t status=fn(x0,&input1,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_QB_SEIDEL_SUMS "QQB$"
#define ARGS_QB_SEIDEL_SUMS XLOPER12 * x0, double x1
#define CALL_QB_SEIDEL_SUMS(c) shape_QB_SEIDEL_SUMS(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_QB_SEIDEL_SUMS(int32_t (*fn)(const rm_paraxial_seidel_sums *, double, rm_paraxial_seidel_sums *, rm_paraxial_error_detail *), ARGS_QB_SEIDEL_SUMS) {
    double a0[5]; rm_paraxial_seidel_sums input0; if (!numbers(x0,a0,5)) { return error(xlerrValue); } memcpy(&input0,a0,sizeof(input0));
    rm_paraxial_seidel_sums out={0}; double values[5]; int32_t status=fn(&input0,x1,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,5); }
#define TYPE_BBBBBB_SEIDEL_SUMS "QBBBBBB$"
#define ARGS_BBBBBB_SEIDEL_SUMS double x0, double x1, double x2, double x3, double x4, double x5
#define CALL_BBBBBB_SEIDEL_SUMS(c) shape_BBBBBB_SEIDEL_SUMS(rm_paraxial_##c,x0,x1,x2,x3,x4,x5)
static XLOPER12 *shape_BBBBBB_SEIDEL_SUMS(int32_t (*fn)(double, double, double, double, double, double, rm_paraxial_seidel_sums *, rm_paraxial_error_detail *), ARGS_BBBBBB_SEIDEL_SUMS) {
    rm_paraxial_seidel_sums out={0}; double values[5]; int32_t status=fn(x0,x1,x2,x3,x4,x5,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,5); }
/* Whole-number arguments arrive from Excel as doubles; a fraction, a negative or a huge value is #NUM!. */
static int whole(double v, double low, double high, double *out) {
    if (!(v >= low && v <= high) || v != (double)(int64_t)v) { return 0; } *out=v; return 1;
}
static int read_list(XLOPER12 *input, double *values, int32_t *count) {
    XLOPER12 converted = {0}; XLOPER12 type = {.val.w=xltypeMulti,.xltype=xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || Excel12v(xlCoerce,&converted,2,args) != xlretSuccess) { return 0; }
    int ok=(converted.xltype & 0xfffU) == xltypeMulti && converted.val.array.lparray != NULL && converted.val.array.rows > 0 && converted.val.array.columns > 0;
    if (ok) {
        const int64_t n=(int64_t)converted.val.array.rows*converted.val.array.columns;
        ok=n <= *count; if (ok) { *count=(int32_t)n; }
        for (int32_t i=0; ok && i<*count; ++i) { const XLOPER12 *cell=&converted.val.array.lparray[i]; if (cell->xltype != xltypeNum) { ok=0; } else { values[i]=cell->val.num; } }
    }
    XLOPER12 *release[] = {&converted}; (void)Excel12v(xlFree,NULL,1,release); return ok;
}
#define TYPE_BBB_PAIR "QBBB$"
#define ARGS_BBB_PAIR double x0, double x1, double x2
#define CALL_BBB_PAIR(c) shape_BBB_PAIR(rm_paraxial_##c,x0,x1,x2)
static XLOPER12 *shape_BBB_PAIR(int32_t (*fn)(double, double, double, double *, double *, rm_paraxial_error_detail *), ARGS_BBB_PAIR) {
    double out[2]={0}; int32_t status=fn(x0,x1,x2,out,out+1,NULL); return output(status,out,2); }
#define TYPE_BBBBB_PAIR "QBBBBB$"
#define ARGS_BBBBB_PAIR double x0, double x1, double x2, double x3, double x4
#define CALL_BBBBB_PAIR(c) shape_BBBBB_PAIR(rm_paraxial_##c,x0,x1,x2,x3,x4)
static XLOPER12 *shape_BBBBB_PAIR(int32_t (*fn)(double, double, double, double, double, double *, double *, rm_paraxial_error_detail *), ARGS_BBBBB_PAIR) {
    double out[2]={0}; int32_t status=fn(x0,x1,x2,x3,x4,out,out+1,NULL); return output(status,out,2); }
#define TYPE_BBUU_DOUBLE "QBBBB$"
#define ARGS_BBUU_DOUBLE double x0, double x1, double x2, double x3
#define CALL_BBUU_DOUBLE(c) shape_BBUU_DOUBLE(rm_paraxial_##c,x0,x1,x2,x3)
static XLOPER12 *shape_BBUU_DOUBLE(int32_t (*fn)(double, double, uint32_t, uint32_t, double *, rm_paraxial_error_detail *), ARGS_BBUU_DOUBLE) {
    double m; double n; if (!whole(x2,0,4294967295.0,&m) || !whole(x3,0,4294967295.0,&n)) { return error(xlerrNum); }
    double out=0; int32_t status=fn(x0,x1,(uint32_t)m,(uint32_t)n,&out,NULL); return output(status,&out,1); }
#define TYPE_BBUS_DOUBLE "QBBBB$"
#define ARGS_BBUS_DOUBLE double x0, double x1, double x2, double x3
#define CALL_BBUS_DOUBLE(c) shape_BBUS_DOUBLE(rm_paraxial_##c,x0,x1,x2,x3)
static XLOPER12 *shape_BBUS_DOUBLE(int32_t (*fn)(double, double, uint32_t, int32_t, double *, rm_paraxial_error_detail *), ARGS_BBUS_DOUBLE) {
    double p; double l; if (!whole(x2,0,4294967295.0,&p) || !whole(x3,-2147483648.0,2147483647.0,&l)) { return error(xlerrNum); }
    double out=0; int32_t status=fn(x0,x1,(uint32_t)p,(int32_t)l,&out,NULL); return output(status,&out,1); }
#define TYPE_UUBBBBBB_DOUBLE "QBBBBBBBB$"
#define ARGS_UUBBBBBB_DOUBLE double x0, double x1, double x2, double x3, double x4, double x5, double x6, double x7
#define CALL_UUBBBBBB_DOUBLE(c) shape_UUBBBBBB_DOUBLE(rm_paraxial_##c,x0,x1,x2,x3,x4,x5,x6,x7)
static XLOPER12 *shape_UUBBBBBB_DOUBLE(int32_t (*fn)(uint32_t, uint32_t, double, double, double, double, double, double, double *, rm_paraxial_error_detail *), ARGS_UUBBBBBB_DOUBLE) {
    double l; double m; if (!whole(x0,0,4294967295.0,&l) || !whole(x1,0,4294967295.0,&m)) { return error(xlerrNum); }
    double out=0; int32_t status=fn((uint32_t)l,(uint32_t)m,x2,x3,x4,x5,x6,x7,&out,NULL); return output(status,&out,1); }
#define TYPE_UUBBBBBB_COMPLEX "QBBBBBBBB$"
#define ARGS_UUBBBBBB_COMPLEX double x0, double x1, double x2, double x3, double x4, double x5, double x6, double x7
#define CALL_UUBBBBBB_COMPLEX(c) shape_UUBBBBBB_COMPLEX(rm_paraxial_##c,x0,x1,x2,x3,x4,x5,x6,x7)
static XLOPER12 *shape_UUBBBBBB_COMPLEX(int32_t (*fn)(uint32_t, uint32_t, double, double, double, double, double, double, rm_paraxial_complex *, rm_paraxial_error_detail *), ARGS_UUBBBBBB_COMPLEX) {
    double l; double m; if (!whole(x0,0,4294967295.0,&l) || !whole(x1,0,4294967295.0,&m)) { return error(xlerrNum); }
    rm_paraxial_complex out={0}; double values[2]; int32_t status=fn((uint32_t)l,(uint32_t)m,x2,x3,x4,x5,x6,x7,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_USBBBBBB_DOUBLE "QBBBBBBBB$"
#define ARGS_USBBBBBB_DOUBLE double x0, double x1, double x2, double x3, double x4, double x5, double x6, double x7
#define CALL_USBBBBBB_DOUBLE(c) shape_USBBBBBB_DOUBLE(rm_paraxial_##c,x0,x1,x2,x3,x4,x5,x6,x7)
static XLOPER12 *shape_USBBBBBB_DOUBLE(int32_t (*fn)(uint32_t, int32_t, double, double, double, double, double, double, double *, rm_paraxial_error_detail *), ARGS_USBBBBBB_DOUBLE) {
    double p; double l; if (!whole(x0,0,4294967295.0,&p) || !whole(x1,-2147483648.0,2147483647.0,&l)) { return error(xlerrNum); }
    double out=0; int32_t status=fn((uint32_t)p,(int32_t)l,x2,x3,x4,x5,x6,x7,&out,NULL); return output(status,&out,1); }
#define TYPE_USBBBBBB_COMPLEX "QBBBBBBBB$"
#define ARGS_USBBBBBB_COMPLEX double x0, double x1, double x2, double x3, double x4, double x5, double x6, double x7
#define CALL_USBBBBBB_COMPLEX(c) shape_USBBBBBB_COMPLEX(rm_paraxial_##c,x0,x1,x2,x3,x4,x5,x6,x7)
static XLOPER12 *shape_USBBBBBB_COMPLEX(int32_t (*fn)(uint32_t, int32_t, double, double, double, double, double, double, rm_paraxial_complex *, rm_paraxial_error_detail *), ARGS_USBBBBBB_COMPLEX) {
    double p; double l; if (!whole(x0,0,4294967295.0,&p) || !whole(x1,-2147483648.0,2147483647.0,&l)) { return error(xlerrNum); }
    rm_paraxial_complex out={0}; double values[2]; int32_t status=fn((uint32_t)p,(int32_t)l,x2,x3,x4,x5,x6,x7,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_BBBBBBBBB_COMPLEX "QBBBBBBBBB$"
#define ARGS_BBBBBBBBB_COMPLEX double x0, double x1, double x2, double x3, double x4, double x5, double x6, double x7, double x8
#define CALL_BBBBBBBBB_COMPLEX(c) shape_BBBBBBBBB_COMPLEX(rm_paraxial_##c,x0,x1,x2,x3,x4,x5,x6,x7,x8)
static XLOPER12 *shape_BBBBBBBBB_COMPLEX(int32_t (*fn)(double, double, double, double, double, double, double, double, double, rm_paraxial_complex *, rm_paraxial_error_detail *), ARGS_BBBBBBBBB_COMPLEX) {
    rm_paraxial_complex out={0}; double values[2]; int32_t status=fn(x0,x1,x2,x3,x4,x5,x6,x7,x8,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_QU_RAY_MATRIX "QQB$"
#define ARGS_QU_RAY_MATRIX XLOPER12 * x0, double x1
#define CALL_QU_RAY_MATRIX(c) shape_QU_RAY_MATRIX(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_QU_RAY_MATRIX(int32_t (*fn)(const rm_paraxial_ray_matrix *, uint32_t, rm_paraxial_ray_matrix *, rm_paraxial_error_detail *), ARGS_QU_RAY_MATRIX) {
    double a0[4]; rm_paraxial_ray_matrix input0; double n; if (!numbers(x0,a0,4)) { return error(xlerrValue); } memcpy(&input0,a0,sizeof(input0));
    if (!whole(x1,0,4294967295.0,&n)) { return error(xlerrNum); }
    rm_paraxial_ray_matrix out={0}; double values[4]; int32_t status=fn(&input0,(uint32_t)n,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,4); }
#define TYPE_QQ_OVERLAP "QQQ$"
#define ARGS_QQ_OVERLAP XLOPER12 * x0, XLOPER12 * x1
#define CALL_QQ_OVERLAP(c) shape_QQ_OVERLAP(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_QQ_OVERLAP(int32_t (*fn)(const rm_paraxial_complex *, const rm_paraxial_complex *, double *, rm_paraxial_error_detail *), ARGS_QQ_OVERLAP) {
    double a0[2]; rm_paraxial_complex input0; if (!numbers(x0,a0,2)) { return error(xlerrValue); } memcpy(&input0,a0,sizeof(input0));
    double a1[2]; rm_paraxial_complex input1; if (!numbers(x1,a1,2)) { return error(xlerrValue); } memcpy(&input1,a1,sizeof(input1));
    double out=0; int32_t status=fn(&input0,&input1,&out,NULL); return output(status,&out,1); }
#define TYPE_Q_COMPLEX "QQ$"
#define ARGS_Q_COMPLEX XLOPER12 * x0
#define CALL_Q_COMPLEX(c) shape_Q_COMPLEX(rm_paraxial_##c,x0)
static XLOPER12 *shape_Q_COMPLEX(int32_t (*fn)(const rm_paraxial_ray_matrix *, rm_paraxial_complex *, rm_paraxial_error_detail *), ARGS_Q_COMPLEX) {
    double a0[4]; rm_paraxial_ray_matrix input0; if (!numbers(x0,a0,4)) { return error(xlerrValue); } memcpy(&input0,a0,sizeof(input0));
    rm_paraxial_complex out={0}; double values[2]; int32_t status=fn(&input0,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_QB_IMAGE "QQB$"
#define ARGS_QB_IMAGE XLOPER12 * x0, double x1
#define CALL_QB_IMAGE(c) shape_QB_IMAGE(rm_paraxial_##c,x0,x1)
static XLOPER12 *shape_QB_IMAGE(int32_t (*fn)(const rm_paraxial_ray_matrix *, double, rm_paraxial_image *, rm_paraxial_error_detail *), ARGS_QB_IMAGE) {
    double a0[4]; rm_paraxial_ray_matrix input0; if (!numbers(x0,a0,4)) { return error(xlerrValue); } memcpy(&input0,a0,sizeof(input0));
    rm_paraxial_image out={0}; double values[2]; int32_t status=fn(&input0,x1,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,2); }
#define TYPE_QQQQQ_SEIDEL_SUMS "QQQQQQ$"
#define ARGS_QQQQQ_SEIDEL_SUMS XLOPER12 * x0, XLOPER12 * x1, XLOPER12 * x2, XLOPER12 * x3, XLOPER12 * x4
#define CALL_QQQQQ_SEIDEL_SUMS(c) shape_QQQQQ_SEIDEL_SUMS(rm_paraxial_##c,x0,x1,x2,x3,x4)
static XLOPER12 *shape_QQQQQ_SEIDEL_SUMS(int32_t (*fn)(const double *, size_t, const double *, size_t, const double *, size_t, const rm_paraxial_ray *, const rm_paraxial_ray *, rm_paraxial_seidel_sums *, rm_paraxial_error_detail *), ARGS_QQQQQ_SEIDEL_SUMS) {
    double c[64]; double n[64]; double g[64]; int32_t nc=64; int32_t nn=64; int32_t ng=64; double a3[2]; double a4[2];
    if (!read_list(x0,c,&nc) || !read_list(x1,n,&nn) || !read_list(x2,g,&ng) || !numbers(x3,a3,2) || !numbers(x4,a4,2)) { return error(xlerrValue); }
    rm_paraxial_ray marginal; rm_paraxial_ray chief; memcpy(&marginal,a3,sizeof(marginal)); memcpy(&chief,a4,sizeof(chief));
    rm_paraxial_seidel_sums out={0}; double values[5];
    int32_t status=fn(c,(size_t)nc,n,(size_t)nn,g,(size_t)ng,&marginal,&chief,&out,NULL); memcpy(values,&out,sizeof(out)); return output(status,values,5); }
#define UDF(c, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(ARGS_##shape); \
__declspec(dllexport) XLOPER12 *WINAPI xll_##c(ARGS_##shape) { return CALL_##shape(c); }
#include "udf_list.h"
#undef UDF
#include "xll_u.h"
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
static int register_udf(XLOPER12 *module, const char *function, const char *type, const char *name, const char *help) {
    XCHAR buffers[9][256]; XLOPER12 fields[9]; XLOPER12 answer={0}; XLOPER12 *args[10]={module};
    const char *strings[]={function,type,name,"","1","ricemath paraxial","","",help};
    for (uint64_t i=0; i<9; ++i) {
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
    static const struct { const char *function; const char *type; const char *name; const char *help; } rows[]={
#define UDF(c, id, shape, help) {"xll_" #c,TYPE_##shape,"PARAXIAL." #id,help},
#include "udf_list.h"
#undef UDF
#define UDFU(c, id, type, help) {"xll_u_" #c,type,"PARAXIAL." #id,help},
#include "udf_u_list.h"
#undef UDFU
    }; for (uint64_t i=0; i<sizeof(rows)/sizeof(rows[0]); ++i) { ok &= register_udf(&module,rows[i].function,rows[i].type,rows[i].name,rows[i].help); }
    XLOPER12 *release[]={&module}; (void)Excel12v(xlFree,NULL,1,release); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1.0) { return error(xlerrValue); }
    text(&result,name,"ricemath paraxial"); return &result;
}
