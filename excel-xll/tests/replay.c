/* Fixture transport replay; included by harness.c for the existing gate link. */
#include <stdlib.h>
#include <errno.h>
static const char *const replay_names[] = {
    "propagation",
    "thin_lens",
    "curved_mirror",
    "curved_interface",
    "compose",
    "trace_ray",
    "determinant",
    "rayleigh_range",
    "beam_radius",
    "wavefront_curvature",
    "gouy_phase",
    "divergence_half_angle",
    "waist_from_beam",
    "transform_q",
    "waist_after_system",
    "g_parameter",
    "cavity_waist",
    "gouy_phase_one_pass",
    "thick_lens_matrix",
    "thick_lens_focal_length",
    "thin_lens_image",
    "cardinal_points",
    "surface_seidel",
    "mirror_spot_radii",
    "system_matrix",
    "mode_overlap",
    "mode_matching_distances",
    "system_image",
    "matrix_from_cardinal",
    "round_trip_stability",
    "round_trip_q",
    "round_trip_gouy",
    "rayleigh_range_m2",
    "divergence_half_angle_m2",
    "gouy_phase_hermite_gauss",
    "gouy_phase_laguerre_gauss",
    "abbe_number",
    "partial_dispersion",
    "axial_colour",
    "achromat_powers",
    "secondary_spectrum",
    "grin_medium",
    "matrix_power",
    "real_refract",
    "real_transfer",
    "system_seidel",
    "stop_shift_seidel",
    "thin_lens_seidel",
    "best_form_shape",
};
static int required_udf(unsigned id) {
    switch (id) { case 0: case 1: case 2: case 3: case 4: case 5: case 6: case 7: case 8: case 9: case 10: case 11: case 12: case 13: case 14: case 15: case 16: case 17: case 18: case 19: case 20: case 21: case 22: case 23: case 24: case 36: case 37: case 38: case 40: case 41: case 43: case 44: case 46: case 47: case 48: return 1; default: return 0; }
}
static int listed_udf(const char *name) {
#define UDF(c, id, shape, help) if (strcmp(name,#c) == 0) { return 1; }
#include "udf_list.h"
#undef UDF
    return 0;
}
static size_t decode_bits(char *s, double *values, size_t capacity) {
    if (strcmp(s,"-") == 0) { return 0; }
    size_t n=0; char *token=strtok(s,";");
    while (token != NULL) {
        char *end=NULL; errno=0; uint64_t bits=strtoull(token,&end,16);
        if (strlen(token) != 16 || end == token || *end != 0 || errno != 0 || n == capacity) { return SIZE_MAX; }
        memcpy(&values[n],&bits,sizeof(bits)); ++n; token=strtok(NULL,";");
    } return n;
}
static XLOPER12 *replay_call(HMODULE dll, unsigned id, double *a, size_t n, double *c_values, size_t *c_count, int32_t *c_status) {
    XLOPER12 cells[256]; XLOPER12 q[2];
    for (size_t i=0; i<n; ++i) { cells[i]=(XLOPER12){.val.num=a[i],.xltype=xltypeNum}; }
    switch (id) {
    case 0: {
        if (n != 1) { return NULL; } rm_paraxial_ray_matrix value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_propagation");
        *c_status=rm_paraxial_propagation(a[0],&value,NULL); *c_count=4; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0]); }
    case 1: {
        if (n != 1) { return NULL; } rm_paraxial_ray_matrix value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_thin_lens");
        *c_status=rm_paraxial_thin_lens(a[0],&value,NULL); *c_count=4; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0]); }
    case 2: {
        if (n != 1) { return NULL; } rm_paraxial_ray_matrix value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_curved_mirror");
        *c_status=rm_paraxial_curved_mirror(a[0],&value,NULL); *c_count=4; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0]); }
    case 3: {
        if (n != 3) { return NULL; } rm_paraxial_ray_matrix value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_curved_interface");
        *c_status=rm_paraxial_curved_interface(a[0],a[1],a[2],&value,NULL); *c_count=4; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2]); }
    case 4: {
        if (n != 8) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,a+0,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_ray_matrix input1; memcpy(&input1,a+4,sizeof(input1)); q[1]=(XLOPER12){.val.array={cells+4,1,4},.xltype=xltypeMulti}; rm_paraxial_ray_matrix value={0};
        typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_compose");
        *c_status=rm_paraxial_compose(&input0,&input1,&value,NULL); *c_count=4; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(&q[0],&q[1]); }
    case 5: {
        if (n != 6) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,a+0,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_ray input1; memcpy(&input1,a+4,sizeof(input1)); q[1]=(XLOPER12){.val.array={cells+4,1,2},.xltype=xltypeMulti}; rm_paraxial_ray value={0};
        typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_trace_ray");
        *c_status=rm_paraxial_trace_ray(&input0,&input1,&value,NULL); *c_count=2; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(&q[0],&q[1]); }
    case 6: {
        if (n != 4) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,a+0,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+0,1,4},.xltype=xltypeMulti}; double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_determinant");
        *c_status=rm_paraxial_determinant(&input0,&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(&q[0]); }
    case 7: {
        if (n != 3) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_rayleigh_range");
        *c_status=rm_paraxial_rayleigh_range(a[0],a[1],a[2],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2]); }
    case 8: {
        if (n != 3) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_beam_radius");
        *c_status=rm_paraxial_beam_radius(a[0],a[1],a[2],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2]); }
    case 9: {
        if (n != 2) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_wavefront_curvature");
        *c_status=rm_paraxial_wavefront_curvature(a[0],a[1],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1]); }
    case 10: {
        if (n != 2) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_gouy_phase");
        *c_status=rm_paraxial_gouy_phase(a[0],a[1],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1]); }
    case 11: {
        if (n != 3) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_divergence_half_angle");
        *c_status=rm_paraxial_divergence_half_angle(a[0],a[1],a[2],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2]); }
    case 12: {
        if (n != 4) { return NULL; } rm_paraxial_waist value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_waist_from_beam");
        *c_status=rm_paraxial_waist_from_beam(a[0],a[1],a[2],a[3],&value,NULL); *c_count=2; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],a[3]); }
    case 13: {
        if (n != 6) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,a+0,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_complex input1; memcpy(&input1,a+4,sizeof(input1)); q[1]=(XLOPER12){.val.array={cells+4,1,2},.xltype=xltypeMulti}; rm_paraxial_complex value={0};
        typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_transform_q");
        *c_status=rm_paraxial_transform_q(&input0,&input1,&value,NULL); *c_count=2; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(&q[0],&q[1]); }
    case 14: {
        if (n != 9) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,a+0,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_waist input1; memcpy(&input1,a+4,sizeof(input1)); q[1]=(XLOPER12){.val.array={cells+4,1,2},.xltype=xltypeMulti}; rm_paraxial_waist value={0};
        typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,XLOPER12 *,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_waist_after_system");
        *c_status=rm_paraxial_waist_after_system(&input0,&input1,a[6],a[7],a[8],&value,NULL); *c_count=2; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(&q[0],&q[1],a[6],a[7],a[8]); }
    case 15: {
        if (n != 2) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_g_parameter");
        *c_status=rm_paraxial_g_parameter(a[0],a[1],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1]); }
    case 16: {
        if (n != 4) { return NULL; } rm_paraxial_waist value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_cavity_waist");
        *c_status=rm_paraxial_cavity_waist(a[0],a[1],a[2],a[3],&value,NULL); *c_count=2; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],a[3]); }
    case 17: {
        if (n != 3) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_gouy_phase_one_pass");
        *c_status=rm_paraxial_gouy_phase_one_pass(a[0],a[1],a[2],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2]); }
    case 18: {
        if (n != 5) { return NULL; } rm_paraxial_ray_matrix value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_thick_lens_matrix");
        *c_status=rm_paraxial_thick_lens_matrix(a[0],a[1],a[2],a[3],a[4],&value,NULL); *c_count=4; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],a[3],a[4]); }
    case 19: {
        if (n != 5) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_thick_lens_focal_length");
        *c_status=rm_paraxial_thick_lens_focal_length(a[0],a[1],a[2],a[3],a[4],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],a[3],a[4]); }
    case 20: {
        if (n != 2) { return NULL; } rm_paraxial_image value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_thin_lens_image");
        *c_status=rm_paraxial_thin_lens_image(a[0],a[1],&value,NULL); *c_count=2; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1]); }
    case 21: {
        if (n != 6) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,a+0,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_cardinal_points_result value={0};
        typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_cardinal_points");
        *c_status=rm_paraxial_cardinal_points(&input0,a[4],a[5],&value,NULL); *c_count=7; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(&q[0],a[4],a[5]); }
    case 22: {
        if (n != 7) { return NULL; } rm_paraxial_ray input0; memcpy(&input0,a+3,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+3,1,2},.xltype=xltypeMulti}; rm_paraxial_ray input1; memcpy(&input1,a+5,sizeof(input1)); q[1]=(XLOPER12){.val.array={cells+5,1,2},.xltype=xltypeMulti}; rm_paraxial_seidel_sums value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,XLOPER12 *,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_surface_seidel");
        *c_status=rm_paraxial_surface_seidel(a[0],a[1],a[2],&input0,&input1,&value,NULL); *c_count=5; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],&q[0],&q[1]); }
    case 23: {
        if (n != 4) { return NULL; } double value[2]={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_mirror_spot_radii");
        *c_status=rm_paraxial_mirror_spot_radii(a[0],a[1],a[2],a[3],value,value+1,NULL); *c_count=2; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],a[3]); }
    case 24: {
        if (n%4 != 0 || n > 256) { return NULL; } rm_paraxial_ray_matrix input0[64]; memcpy(input0,a,n*sizeof(double)); q[0]=(XLOPER12){.val.array={cells+0,(int32_t)(n/4),4},.xltype=xltypeMulti}; rm_paraxial_ray_matrix value={0};
        typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_system_matrix");
        *c_status=rm_paraxial_system_matrix(input0,n/4,&value,NULL); *c_count=4; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(&q[0]); }
    case 36: {
        if (n != 3) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_abbe_number");
        *c_status=rm_paraxial_abbe_number(a[0],a[1],a[2],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2]); }
    case 37: {
        if (n != 4) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_partial_dispersion");
        *c_status=rm_paraxial_partial_dispersion(a[0],a[1],a[2],a[3],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],a[3]); }
    case 38: {
        if (n != 2) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_axial_colour");
        *c_status=rm_paraxial_axial_colour(a[0],a[1],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1]); }
    case 40: {
        if (n != 5) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_secondary_spectrum");
        *c_status=rm_paraxial_secondary_spectrum(a[0],a[1],a[2],a[3],a[4],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],a[3],a[4]); }
    case 41: {
        if (n != 2) { return NULL; } rm_paraxial_ray_matrix value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_grin_medium");
        *c_status=rm_paraxial_grin_medium(a[0],a[1],&value,NULL); *c_count=4; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1]); }
    case 43: {
        if (n != 5) { return NULL; } rm_paraxial_ray input0; memcpy(&input0,a+3,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+3,1,2},.xltype=xltypeMulti}; rm_paraxial_ray value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_real_refract");
        *c_status=rm_paraxial_real_refract(a[0],a[1],a[2],&input0,&value,NULL); *c_count=2; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],&q[0]); }
    case 44: {
        if (n != 3) { return NULL; } rm_paraxial_ray input0; memcpy(&input0,a+1,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+1,1,2},.xltype=xltypeMulti}; rm_paraxial_ray value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_real_transfer");
        *c_status=rm_paraxial_real_transfer(a[0],&input0,&value,NULL); *c_count=2; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],&q[0]); }
    case 46: {
        if (n != 6) { return NULL; } rm_paraxial_seidel_sums input0; memcpy(&input0,a+0,sizeof(input0)); q[0]=(XLOPER12){.val.array={cells+0,1,5},.xltype=xltypeMulti}; rm_paraxial_seidel_sums value={0};
        typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_stop_shift_seidel");
        *c_status=rm_paraxial_stop_shift_seidel(&input0,a[5],&value,NULL); *c_count=5; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(&q[0],a[5]); }
    case 47: {
        if (n != 6) { return NULL; } rm_paraxial_seidel_sums value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_thin_lens_seidel");
        *c_status=rm_paraxial_thin_lens_seidel(a[0],a[1],a[2],a[3],a[4],a[5],&value,NULL); *c_count=5; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1],a[2],a[3],a[4],a[5]); }
    case 48: {
        if (n != 2) { return NULL; } double value={0};
        typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(dll,"xll_best_form_shape");
        *c_status=rm_paraxial_best_form_shape(a[0],a[1],&value,NULL); *c_count=1; memcpy(c_values,&value,sizeof(value));
        return fn == NULL ? NULL : fn(a[0],a[1]); }
    default: return NULL;
    }
}
static unsigned replay(HMODULE dll, const char *path) {
    FILE *stream=fopen(path,"r"); if (stream == NULL) { (void)fprintf(stderr,"Missing results file: %s\n",path); return 1; }
    char line[65536]; unsigned rows=0, total=0, skipped=0, diffs=0, end_count=0; unsigned seen[49]={0}; int ended=0;
    while (fgets(line,sizeof(line),stream) != NULL) {
        if (strncmp(line,"END ",4) == 0) { if (ended || sscanf(line,"END %u",&end_count) != 1) { ++diffs; } ended=1; continue; }
        ++total; char *f[8]; char *cursor=line; size_t fields=0;
        while (fields<8) { f[fields++]=cursor; char *tab=strchr(cursor,'\t'); if (tab == NULL) { break; } *tab=0; cursor=tab+1; }
        unsigned id=0, status=0;
        if (ended || fields != 8 || strcmp(f[0],"R") != 0 || sscanf(f[2],"%u",&id) != 1 || id>=49 || sscanf(f[6],"%u",&status) != 1) { ++diffs; continue; }
        if (strcmp(f[1],"f64") != 0) { if (strcmp(f[1],"f32") != 0) { ++diffs; } continue; }
        if (!required_udf(id)) { ++skipped; continue; }
        double a[256], expected[7], c_values[7]; size_t n=decode_bits(f[4],a,256), count=decode_bits(f[5],expected,7), c_count=0; int32_t c_status=0;
        if (n == SIZE_MAX || count == SIZE_MAX) { ++diffs; continue; }
        XLOPER12 *out=replay_call(dll,id,a,n,c_values,&c_count,&c_status); ++rows;
        unsigned before=failures;
        if (out == NULL) { check(0); }
        else if (status != 0) { int32_t kind=rm_paraxial_error_kind((int32_t)status); error_is(out,kind == 1 || kind == 2 ? xlerrNum : xlerrValue); check(count == 0); }
        else { parity(out,expected,count); check(c_status == 0 && c_count == count); if (c_count == count) { parity(out,c_values,count); } ++seen[id]; }
        if (failures != before) { if (diffs<10) { (void)fprintf(stderr,"Replay difference: %s %s\n",replay_names[id],f[3]); } ++diffs; }
    }
    if (ferror(stream) || !ended || end_count != total) { ++diffs; }
    (void)fclose(stream);
    for (unsigned id=0; id<49; ++id) { if (required_udf(id) && (!listed_udf(replay_names[id]) || seen[id] == 0)) {
        (void)fprintf(stderr,"Missing UDF or valid replay: rm_paraxial_%s\n",replay_names[id]); ++diffs;
    } }
    (void)printf("XLL replay: %u registered f64 rows, %u unregistered f64 rows, %u differences\n",rows,skipped,diffs);
    return diffs;
}
