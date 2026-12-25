/* Fixture replay included by harness.c (.inc: not a separate unit) for the existing gate link. */
#include <stdlib.h>
#include <errno.h>
#include <limits.h>
typedef struct { HMODULE dll; double a[256]; uint64_t n; XLOPER12 cells[256]; XLOPER12 q[2]; double c_values[7]; uint64_t c_count; int32_t c_status; } ReplayInput;
static XLOPER12 *replay_propagation(ReplayInput *r) {
    if (r->n != 1) { return NULL; } rm_paraxial_ray_matrix value={0};         typedef XLOPER12 *(WINAPI *Fn)(double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_propagation");         r->c_status=rm_paraxial_propagation(r->a[0],&value,NULL); r->c_count=4; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0]);
}
static XLOPER12 *replay_thin_lens(ReplayInput *r) {
    if (r->n != 1) { return NULL; } rm_paraxial_ray_matrix value={0};         typedef XLOPER12 *(WINAPI *Fn)(double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_thin_lens");         r->c_status=rm_paraxial_thin_lens(r->a[0],&value,NULL); r->c_count=4; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0]);
}
static XLOPER12 *replay_curved_mirror(ReplayInput *r) {
    if (r->n != 1) { return NULL; } rm_paraxial_ray_matrix value={0};         typedef XLOPER12 *(WINAPI *Fn)(double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_curved_mirror");         r->c_status=rm_paraxial_curved_mirror(r->a[0],&value,NULL); r->c_count=4; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0]);
}
static XLOPER12 *replay_curved_interface(ReplayInput *r) {
    if (r->n != 3) { return NULL; } rm_paraxial_ray_matrix value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_curved_interface");         r->c_status=rm_paraxial_curved_interface(r->a[0],r->a[1],r->a[2],&value,NULL); r->c_count=4; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2]);
}
static XLOPER12 *replay_compose(ReplayInput *r) {
    if (r->n != 8) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,r->a+0,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_ray_matrix input1; memcpy(&input1,r->a+4,sizeof(input1)); r->q[1]=(XLOPER12){.val.array={r->cells+4,1,4},.xltype=xltypeMulti}; rm_paraxial_ray_matrix value={0};         typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_compose");         r->c_status=rm_paraxial_compose(&input0,&input1,&value,NULL); r->c_count=4; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(&r->q[0],&r->q[1]);
}
static XLOPER12 *replay_trace_ray(ReplayInput *r) {
    if (r->n != 6) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,r->a+0,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_ray input1; memcpy(&input1,r->a+4,sizeof(input1)); r->q[1]=(XLOPER12){.val.array={r->cells+4,1,2},.xltype=xltypeMulti}; rm_paraxial_ray value={0};         typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_trace_ray");         r->c_status=rm_paraxial_trace_ray(&input0,&input1,&value,NULL); r->c_count=2; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(&r->q[0],&r->q[1]);
}
static XLOPER12 *replay_determinant(ReplayInput *r) {
    if (r->n != 4) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,r->a+0,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+0,1,4},.xltype=xltypeMulti}; double value={0};         typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_determinant");         r->c_status=rm_paraxial_determinant(&input0,&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(&r->q[0]);
}
static XLOPER12 *replay_rayleigh_range(ReplayInput *r) {
    if (r->n != 3) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_rayleigh_range");         r->c_status=rm_paraxial_rayleigh_range(r->a[0],r->a[1],r->a[2],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2]);
}
static XLOPER12 *replay_beam_radius(ReplayInput *r) {
    if (r->n != 3) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_beam_radius");         r->c_status=rm_paraxial_beam_radius(r->a[0],r->a[1],r->a[2],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2]);
}
static XLOPER12 *replay_wavefront_curvature(ReplayInput *r) {
    if (r->n != 2) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_wavefront_curvature");         r->c_status=rm_paraxial_wavefront_curvature(r->a[0],r->a[1],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1]);
}
static XLOPER12 *replay_gouy_phase(ReplayInput *r) {
    if (r->n != 2) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_gouy_phase");         r->c_status=rm_paraxial_gouy_phase(r->a[0],r->a[1],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1]);
}
static XLOPER12 *replay_divergence_half_angle(ReplayInput *r) {
    if (r->n != 3) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_divergence_half_angle");         r->c_status=rm_paraxial_divergence_half_angle(r->a[0],r->a[1],r->a[2],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2]);
}
static XLOPER12 *replay_waist_from_beam(ReplayInput *r) {
    if (r->n != 4) { return NULL; } rm_paraxial_waist value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_waist_from_beam");         r->c_status=rm_paraxial_waist_from_beam(r->a[0],r->a[1],r->a[2],r->a[3],&value,NULL); r->c_count=2; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3]);
}
static XLOPER12 *replay_transform_q(ReplayInput *r) {
    if (r->n != 6) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,r->a+0,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_complex input1; memcpy(&input1,r->a+4,sizeof(input1)); r->q[1]=(XLOPER12){.val.array={r->cells+4,1,2},.xltype=xltypeMulti}; rm_paraxial_complex value={0};         typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_transform_q");         r->c_status=rm_paraxial_transform_q(&input0,&input1,&value,NULL); r->c_count=2; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(&r->q[0],&r->q[1]);
}
static XLOPER12 *replay_waist_after_system(ReplayInput *r) {
    if (r->n != 9) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,r->a+0,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_waist input1; memcpy(&input1,r->a+4,sizeof(input1)); r->q[1]=(XLOPER12){.val.array={r->cells+4,1,2},.xltype=xltypeMulti}; rm_paraxial_waist value={0};         typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,XLOPER12 *,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_waist_after_system");         r->c_status=rm_paraxial_waist_after_system(&input0,&input1,r->a[6],r->a[7],r->a[8],&value,NULL); r->c_count=2; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(&r->q[0],&r->q[1],r->a[6],r->a[7],r->a[8]);
}
static XLOPER12 *replay_g_parameter(ReplayInput *r) {
    if (r->n != 2) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_g_parameter");         r->c_status=rm_paraxial_g_parameter(r->a[0],r->a[1],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1]);
}
static XLOPER12 *replay_cavity_waist(ReplayInput *r) {
    if (r->n != 4) { return NULL; } rm_paraxial_waist value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_cavity_waist");         r->c_status=rm_paraxial_cavity_waist(r->a[0],r->a[1],r->a[2],r->a[3],&value,NULL); r->c_count=2; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3]);
}
static XLOPER12 *replay_gouy_phase_one_pass(ReplayInput *r) {
    if (r->n != 3) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_gouy_phase_one_pass");         r->c_status=rm_paraxial_gouy_phase_one_pass(r->a[0],r->a[1],r->a[2],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2]);
}
static XLOPER12 *replay_thick_lens_matrix(ReplayInput *r) {
    if (r->n != 5) { return NULL; } rm_paraxial_ray_matrix value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_thick_lens_matrix");         r->c_status=rm_paraxial_thick_lens_matrix(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],&value,NULL); r->c_count=4; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4]);
}
static XLOPER12 *replay_thick_lens_focal_length(ReplayInput *r) {
    if (r->n != 5) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_thick_lens_focal_length");         r->c_status=rm_paraxial_thick_lens_focal_length(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4]);
}
static XLOPER12 *replay_thin_lens_image(ReplayInput *r) {
    if (r->n != 2) { return NULL; } rm_paraxial_image value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_thin_lens_image");         r->c_status=rm_paraxial_thin_lens_image(r->a[0],r->a[1],&value,NULL); r->c_count=2; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1]);
}
static XLOPER12 *replay_cardinal_points(ReplayInput *r) {
    if (r->n != 6) { return NULL; } rm_paraxial_ray_matrix input0; memcpy(&input0,r->a+0,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+0,1,4},.xltype=xltypeMulti}; rm_paraxial_cardinal_points_result value={0};         typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_cardinal_points");         r->c_status=rm_paraxial_cardinal_points(&input0,r->a[4],r->a[5],&value,NULL); r->c_count=7; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(&r->q[0],r->a[4],r->a[5]);
}
static XLOPER12 *replay_surface_seidel(ReplayInput *r) {
    if (r->n != 7) { return NULL; } rm_paraxial_ray input0; memcpy(&input0,r->a+3,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+3,1,2},.xltype=xltypeMulti}; rm_paraxial_ray input1; memcpy(&input1,r->a+5,sizeof(input1)); r->q[1]=(XLOPER12){.val.array={r->cells+5,1,2},.xltype=xltypeMulti}; rm_paraxial_seidel_sums value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,XLOPER12 *,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_surface_seidel");         r->c_status=rm_paraxial_surface_seidel(r->a[0],r->a[1],r->a[2],&input0,&input1,&value,NULL); r->c_count=5; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],&r->q[0],&r->q[1]);
}
static XLOPER12 *replay_mirror_spot_radii(ReplayInput *r) {
    if (r->n != 4) { return NULL; } double value[2]={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_mirror_spot_radii");         r->c_status=rm_paraxial_mirror_spot_radii(r->a[0],r->a[1],r->a[2],r->a[3],value,value+1,NULL); r->c_count=2; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3]);
}
static XLOPER12 *replay_system_matrix(ReplayInput *r) {
    if (r->n%4 != 0 || r->n > 256) { return NULL; } rm_paraxial_ray_matrix input0[64]; memcpy(input0,r->a,r->n*sizeof(double)); r->q[0]=(XLOPER12){.val.array={r->cells+0,(int32_t)(r->n/4),4},.xltype=xltypeMulti}; rm_paraxial_ray_matrix value={0};         typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_system_matrix");         r->c_status=rm_paraxial_system_matrix(input0,r->n/4,&value,NULL); r->c_count=4; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(&r->q[0]);
}
static XLOPER12 *replay_abbe_number(ReplayInput *r) {
    if (r->n != 3) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_abbe_number");         r->c_status=rm_paraxial_abbe_number(r->a[0],r->a[1],r->a[2],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2]);
}
static XLOPER12 *replay_partial_dispersion(ReplayInput *r) {
    if (r->n != 4) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_partial_dispersion");         r->c_status=rm_paraxial_partial_dispersion(r->a[0],r->a[1],r->a[2],r->a[3],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3]);
}
static XLOPER12 *replay_axial_colour(ReplayInput *r) {
    if (r->n != 2) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_axial_colour");         r->c_status=rm_paraxial_axial_colour(r->a[0],r->a[1],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1]);
}
static XLOPER12 *replay_secondary_spectrum(ReplayInput *r) {
    if (r->n != 5) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_secondary_spectrum");         r->c_status=rm_paraxial_secondary_spectrum(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4]);
}
static XLOPER12 *replay_grin_medium(ReplayInput *r) {
    if (r->n != 2) { return NULL; } rm_paraxial_ray_matrix value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_grin_medium");         r->c_status=rm_paraxial_grin_medium(r->a[0],r->a[1],&value,NULL); r->c_count=4; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1]);
}
static XLOPER12 *replay_real_refract(ReplayInput *r) {
    if (r->n != 5) { return NULL; } rm_paraxial_ray input0; memcpy(&input0,r->a+3,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+3,1,2},.xltype=xltypeMulti}; rm_paraxial_ray value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_real_refract");         r->c_status=rm_paraxial_real_refract(r->a[0],r->a[1],r->a[2],&input0,&value,NULL); r->c_count=2; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],&r->q[0]);
}
static XLOPER12 *replay_real_transfer(ReplayInput *r) {
    if (r->n != 3) { return NULL; } rm_paraxial_ray input0; memcpy(&input0,r->a+1,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+1,1,2},.xltype=xltypeMulti}; rm_paraxial_ray value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,XLOPER12 *); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_real_transfer");         r->c_status=rm_paraxial_real_transfer(r->a[0],&input0,&value,NULL); r->c_count=2; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],&r->q[0]);
}
static XLOPER12 *replay_stop_shift_seidel(ReplayInput *r) {
    if (r->n != 6) { return NULL; } rm_paraxial_seidel_sums input0; memcpy(&input0,r->a+0,sizeof(input0)); r->q[0]=(XLOPER12){.val.array={r->cells+0,1,5},.xltype=xltypeMulti}; rm_paraxial_seidel_sums value={0};         typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_stop_shift_seidel");         r->c_status=rm_paraxial_stop_shift_seidel(&input0,r->a[5],&value,NULL); r->c_count=5; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(&r->q[0],r->a[5]);
}
static XLOPER12 *replay_thin_lens_seidel(ReplayInput *r) {
    if (r->n != 6) { return NULL; } rm_paraxial_seidel_sums value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_thin_lens_seidel");         r->c_status=rm_paraxial_thin_lens_seidel(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],&value,NULL); r->c_count=5; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],r->a[5]);
}
static XLOPER12 *replay_best_form_shape(ReplayInput *r) {
    if (r->n != 2) { return NULL; } double value={0};         typedef XLOPER12 *(WINAPI *Fn)(double,double); Fn fn=(Fn)(void (*)(void))GetProcAddress(r->dll,"xll_best_form_shape");         r->c_status=rm_paraxial_best_form_shape(r->a[0],r->a[1],&value,NULL); r->c_count=1; memcpy(r->c_values,&value,sizeof(value)); return fn == NULL ? NULL : fn(r->a[0],r->a[1]);
}
/* The replay of the C library functions that were added later: plain doubles, one or two ranges. */
static void replay_range(ReplayInput *r, uint64_t slot, uint64_t offset, int32_t columns) { r->q[slot]=(XLOPER12){.val.array={r->cells+offset,1,columns},.xltype=xltypeMulti}; }
static XLOPER12 *replay_done(ReplayInput *r, const void *value, uint64_t count, XLOPER12 *out) { r->c_count=count; memcpy(r->c_values,value,count*sizeof(double)); return out; }
#define REPLAY_PROC(type, name) ((type)(void (*)(void))GetProcAddress(r->dll,name))
static XLOPER12 *replay_mode_overlap(ReplayInput *r) {
    if (r->n != 4) { return NULL; } rm_paraxial_complex q1; rm_paraxial_complex q2; memcpy(&q1,r->a,sizeof(q1)); memcpy(&q2,r->a+2,sizeof(q2));
    replay_range(r,0,0,2); replay_range(r,1,2,2); double value=0; typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *, XLOPER12 *); Fn fn=REPLAY_PROC(Fn,"xll_mode_overlap");
    r->c_status=rm_paraxial_mode_overlap(&q1,&q2,&value,NULL); return replay_done(r,&value,1,fn == NULL ? NULL : fn(&r->q[0],&r->q[1]));
}
static XLOPER12 *replay_mode_matching_distances(ReplayInput *r) {
    if (r->n != 5) { return NULL; } double value[2]={0}; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_mode_matching_distances");
    r->c_status=rm_paraxial_mode_matching_distances(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],value,value+1,NULL); return replay_done(r,value,2,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4]));
}
static XLOPER12 *replay_system_image(ReplayInput *r) {
    if (r->n != 5) { return NULL; } rm_paraxial_ray_matrix m; memcpy(&m,r->a,sizeof(m)); replay_range(r,0,0,4); rm_paraxial_image value={0};
    typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *, double); Fn fn=REPLAY_PROC(Fn,"xll_system_image");
    r->c_status=rm_paraxial_system_image(&m,r->a[4],&value,NULL); return replay_done(r,&value,2,fn == NULL ? NULL : fn(&r->q[0],r->a[4]));
}
static XLOPER12 *replay_matrix_from_cardinal(ReplayInput *r) {
    if (r->n != 5) { return NULL; } rm_paraxial_ray_matrix value={0}; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_matrix_from_cardinal");
    r->c_status=rm_paraxial_matrix_from_cardinal(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],&value,NULL); return replay_done(r,&value,4,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4]));
}
static XLOPER12 *replay_round_trip_stability(ReplayInput *r) {
    if (r->n != 4) { return NULL; } rm_paraxial_ray_matrix m; memcpy(&m,r->a,sizeof(m)); replay_range(r,0,0,4); double value=0;
    typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *); Fn fn=REPLAY_PROC(Fn,"xll_round_trip_stability");
    r->c_status=rm_paraxial_round_trip_stability(&m,&value,NULL); return replay_done(r,&value,1,fn == NULL ? NULL : fn(&r->q[0]));
}
static XLOPER12 *replay_round_trip_q(ReplayInput *r) {
    if (r->n != 4) { return NULL; } rm_paraxial_ray_matrix m; memcpy(&m,r->a,sizeof(m)); replay_range(r,0,0,4); rm_paraxial_complex value={0};
    typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *); Fn fn=REPLAY_PROC(Fn,"xll_round_trip_q");
    r->c_status=rm_paraxial_round_trip_q(&m,&value,NULL); return replay_done(r,&value,2,fn == NULL ? NULL : fn(&r->q[0]));
}
static XLOPER12 *replay_round_trip_gouy(ReplayInput *r) {
    if (r->n != 4) { return NULL; } rm_paraxial_ray_matrix m; memcpy(&m,r->a,sizeof(m)); replay_range(r,0,0,4); double value=0;
    typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *); Fn fn=REPLAY_PROC(Fn,"xll_round_trip_gouy");
    r->c_status=rm_paraxial_round_trip_gouy(&m,&value,NULL); return replay_done(r,&value,1,fn == NULL ? NULL : fn(&r->q[0]));
}
static XLOPER12 *replay_rayleigh_range_m2(ReplayInput *r) {
    if (r->n != 4) { return NULL; } double value=0; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_rayleigh_range_m2");
    r->c_status=rm_paraxial_rayleigh_range_m2(r->a[0],r->a[1],r->a[2],r->a[3],&value,NULL); return replay_done(r,&value,1,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3]));
}
static XLOPER12 *replay_divergence_half_angle_m2(ReplayInput *r) {
    if (r->n != 4) { return NULL; } double value=0; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_divergence_half_angle_m2");
    r->c_status=rm_paraxial_divergence_half_angle_m2(r->a[0],r->a[1],r->a[2],r->a[3],&value,NULL); return replay_done(r,&value,1,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3]));
}
static XLOPER12 *replay_gouy_phase_hermite_gauss(ReplayInput *r) {
    if (r->n != 4) { return NULL; } double value=0; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_gouy_phase_hermite_gauss");
    r->c_status=rm_paraxial_gouy_phase_hermite_gauss(r->a[0],r->a[1],(uint32_t)r->a[2],(uint32_t)r->a[3],&value,NULL); return replay_done(r,&value,1,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3]));
}
static XLOPER12 *replay_gouy_phase_laguerre_gauss(ReplayInput *r) {
    if (r->n != 4) { return NULL; } double value=0; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_gouy_phase_laguerre_gauss");
    r->c_status=rm_paraxial_gouy_phase_laguerre_gauss(r->a[0],r->a[1],(uint32_t)r->a[2],(int32_t)r->a[3],&value,NULL); return replay_done(r,&value,1,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3]));
}
static XLOPER12 *replay_achromat_powers(ReplayInput *r) {
    if (r->n != 3) { return NULL; } double value[2]={0}; typedef XLOPER12 *(WINAPI *Fn)(double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_achromat_powers");
    r->c_status=rm_paraxial_achromat_powers(r->a[0],r->a[1],r->a[2],value,value+1,NULL); return replay_done(r,value,2,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2]));
}
static XLOPER12 *replay_matrix_power(ReplayInput *r) {
    if (r->n != 5) { return NULL; } rm_paraxial_ray_matrix m; memcpy(&m,r->a,sizeof(m)); replay_range(r,0,0,4); rm_paraxial_ray_matrix value={0};
    typedef XLOPER12 *(WINAPI *Fn)(XLOPER12 *, double); Fn fn=REPLAY_PROC(Fn,"xll_matrix_power");
    r->c_status=rm_paraxial_matrix_power(&m,(uint32_t)r->a[4],&value,NULL); return replay_done(r,&value,4,fn == NULL ? NULL : fn(&r->q[0],r->a[4]));
}
static XLOPER12 *replay_hermite_gauss_amplitude(ReplayInput *r) {
    if (r->n != 8) { return NULL; } double value[2]={0}; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_hermite_gauss_amplitude");
    rm_paraxial_complex out={0}; r->c_status=rm_paraxial_hermite_gauss_amplitude((uint32_t)r->a[0],(uint32_t)r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7],&out,NULL); memcpy(value,&out,sizeof(out)); return replay_done(r,value,2,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7]));
}
static XLOPER12 *replay_hermite_gauss_intensity(ReplayInput *r) {
    if (r->n != 8) { return NULL; } double value[1]={0}; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_hermite_gauss_intensity");
    r->c_status=rm_paraxial_hermite_gauss_intensity((uint32_t)r->a[0],(uint32_t)r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7],value,NULL); return replay_done(r,value,1,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7]));
}
static XLOPER12 *replay_laguerre_gauss_amplitude(ReplayInput *r) {
    if (r->n != 8) { return NULL; } double value[2]={0}; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_laguerre_gauss_amplitude");
    rm_paraxial_complex out={0}; r->c_status=rm_paraxial_laguerre_gauss_amplitude((uint32_t)r->a[0],(int32_t)r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7],&out,NULL); memcpy(value,&out,sizeof(out)); return replay_done(r,value,2,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7]));
}
static XLOPER12 *replay_laguerre_gauss_intensity(ReplayInput *r) {
    if (r->n != 8) { return NULL; } double value[1]={0}; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_laguerre_gauss_intensity");
    r->c_status=rm_paraxial_laguerre_gauss_intensity((uint32_t)r->a[0],(int32_t)r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7],value,NULL); return replay_done(r,value,1,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7]));
}
static XLOPER12 *replay_elliptical_gauss_amplitude(ReplayInput *r) {
    if (r->n != 9) { return NULL; } double value[2]={0}; typedef XLOPER12 *(WINAPI *Fn)(double,double,double,double,double,double,double,double,double); Fn fn=REPLAY_PROC(Fn,"xll_elliptical_gauss_amplitude");
    rm_paraxial_complex out={0}; r->c_status=rm_paraxial_elliptical_gauss_amplitude(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7],r->a[8],&out,NULL); memcpy(value,&out,sizeof(out)); return replay_done(r,value,2,fn == NULL ? NULL : fn(r->a[0],r->a[1],r->a[2],r->a[3],r->a[4],r->a[5],r->a[6],r->a[7],r->a[8]));
}
typedef struct { const char *name; XLOPER12 *(*call)(ReplayInput *); } ReplayCase;
static const ReplayCase replay_cases[54] = {
    [0]={"propagation",replay_propagation},     [1]={"thin_lens",replay_thin_lens},     [2]={"curved_mirror",replay_curved_mirror},     [3]={"curved_interface",replay_curved_interface},
    [4]={"compose",replay_compose},     [5]={"trace_ray",replay_trace_ray},     [6]={"determinant",replay_determinant},     [7]={"rayleigh_range",replay_rayleigh_range},
    [8]={"beam_radius",replay_beam_radius},     [9]={"wavefront_curvature",replay_wavefront_curvature},     [10]={"gouy_phase",replay_gouy_phase},     [11]={"divergence_half_angle",replay_divergence_half_angle},
    [12]={"waist_from_beam",replay_waist_from_beam},     [13]={"transform_q",replay_transform_q},     [14]={"waist_after_system",replay_waist_after_system},     [15]={"g_parameter",replay_g_parameter},
    [16]={"cavity_waist",replay_cavity_waist},     [17]={"gouy_phase_one_pass",replay_gouy_phase_one_pass},     [18]={"thick_lens_matrix",replay_thick_lens_matrix},     [19]={"thick_lens_focal_length",replay_thick_lens_focal_length},
    [20]={"thin_lens_image",replay_thin_lens_image},     [21]={"cardinal_points",replay_cardinal_points},     [22]={"surface_seidel",replay_surface_seidel},     [23]={"mirror_spot_radii",replay_mirror_spot_radii},
    [24]={"system_matrix",replay_system_matrix},     [25]={"mode_overlap",replay_mode_overlap},     [26]={"mode_matching_distances",replay_mode_matching_distances},     [27]={"system_image",replay_system_image},
    [28]={"matrix_from_cardinal",replay_matrix_from_cardinal},     [29]={"round_trip_stability",replay_round_trip_stability},     [30]={"round_trip_q",replay_round_trip_q},     [31]={"round_trip_gouy",replay_round_trip_gouy},
    [32]={"rayleigh_range_m2",replay_rayleigh_range_m2},     [33]={"divergence_half_angle_m2",replay_divergence_half_angle_m2},     [34]={"gouy_phase_hermite_gauss",replay_gouy_phase_hermite_gauss},     [35]={"gouy_phase_laguerre_gauss",replay_gouy_phase_laguerre_gauss},
    [39]={"achromat_powers",replay_achromat_powers},     [42]={"matrix_power",replay_matrix_power},     [36]={"abbe_number",replay_abbe_number},     [37]={"partial_dispersion",replay_partial_dispersion},     [38]={"axial_colour",replay_axial_colour},
    [40]={"secondary_spectrum",replay_secondary_spectrum},     [41]={"grin_medium",replay_grin_medium},     [43]={"real_refract",replay_real_refract},     [44]={"real_transfer",replay_real_transfer},
    [46]={"stop_shift_seidel",replay_stop_shift_seidel},     [47]={"thin_lens_seidel",replay_thin_lens_seidel},     [48]={"best_form_shape",replay_best_form_shape},
    [49]={"hermite_gauss_amplitude",replay_hermite_gauss_amplitude},     [50]={"hermite_gauss_intensity",replay_hermite_gauss_intensity},     [51]={"laguerre_gauss_amplitude",replay_laguerre_gauss_amplitude},
    [52]={"laguerre_gauss_intensity",replay_laguerre_gauss_intensity},     [53]={"elliptical_gauss_amplitude",replay_elliptical_gauss_amplitude},
};
static int listed_udf(const char *name) {
    static const char *const names[]={
#define UDF(c, id, shape, help) #c,
#include "udf_list.h"
#undef UDF
    }; for (uint64_t i=0; i<sizeof(names)/sizeof(names[0]); ++i) { if (strcmp(name,names[i]) == 0) { return 1; } } return 0;
}
static unsigned decimal(const char *s) {
    char *end=NULL; errno=0; unsigned long value=strtoul(s,&end,10);
    if (*s < '0' || *s > '9' || *end != 0 || errno != 0 || value >= UINT_MAX) { return UINT_MAX; } return (unsigned)value;
}
static uint64_t decode_bits(char *s, double *values, uint64_t capacity) {
    if (strcmp(s,"-") == 0) { return 0; } uint64_t n=0; const char *token=strtok(s,";");
    while (token != NULL) {
        char *end=NULL; errno=0; uint64_t bits=strtoull(token,&end,16);
        if (strlen(token) != 16 || end == token || *end != 0 || errno != 0 || n == capacity) { return SIZE_MAX; }
        memcpy(&values[n],&bits,sizeof(bits)); ++n; token=strtok(NULL,";");
    } return n;
}
typedef struct { ReplayInput input; unsigned rows; unsigned total; unsigned skipped; unsigned diffs; unsigned seen[54]; unsigned end_count; int ended; } ReplayState;
static int replay_parity(const XLOPER12 *out, const double *expected, uint64_t count) {
    if (out == NULL || count == 0) { return 0; }
    if (count == 1) { return out->xltype == xltypeNum && same_bits(out->val.num,*expected); }
    if (out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != (int32_t)count || out->val.array.lparray == NULL) { return 0; }
    for (uint64_t i=0; i<count; ++i) { const XLOPER12 *cell=&out->val.array.lparray[i]; if (cell->xltype != xltypeNum || !same_bits(cell->val.num,expected[i])) { return 0; } } return 1;
}
static int replay_result(ReplayState *s, char **f, unsigned id, unsigned status) {
    double expected[7]; uint64_t count=decode_bits(f[5],expected,7); s->input.n=decode_bits(f[4],s->input.a,256);
    if (s->input.n == SIZE_MAX || count == SIZE_MAX) { return 0; }
    for (uint64_t i=0; i<s->input.n; ++i) { s->input.cells[i]=(XLOPER12){.val.num=s->input.a[i],.xltype=xltypeNum}; }
    const XLOPER12 *out=replay_cases[id].call(&s->input); ++s->rows;
    if (out == NULL) { return 0; }
    if (status != 0) { int32_t kind=rm_paraxial_error_kind((int32_t)status); int error=kind == 1 || kind == 2 ? xlerrNum : xlerrValue; return count == 0 && out->xltype == xltypeErr && out->val.err == error; }
    ++s->seen[id]; /* The wasm row reader turns the whole number -2^31 into 0 (its magnitude does not fit i32): for that one input the C export is the reference. */
    const int wasm_gap = id == 35 && s->input.n == 4 && s->input.a[3] <= -2147483648.0;
    return s->input.c_status == 0 && s->input.c_count == count && (wasm_gap || replay_parity(out,expected,count)) && replay_parity(out,s->input.c_values,count);
}
static int replay_line(ReplayState *s, char *line) {
    line[strcspn(line,"\r\n")]=0;
    if (strncmp(line,"END ",4) == 0) { if (s->ended) { return 0; } s->ended=1; s->end_count=decimal(line+4); return s->end_count != UINT_MAX; }
    ++s->total; if (s->ended) { return 0; } char *f[8]; char *cursor=line; uint64_t fields=0;
    while (fields<8) { f[fields++]=cursor; char *tab=strchr(cursor,'\t'); if (tab == NULL) { break; } *tab=0; cursor=tab+1; }
    if (fields != 8 || strcmp(f[0],"R") != 0) { return 0; } unsigned id=decimal(f[2]); unsigned status=decimal(f[6]);
    if (id>=54 || status>INT32_MAX) { return 0; }
    if (strcmp(f[1],"f32") == 0) { return 1; } if (strcmp(f[1],"f64") != 0) { return 0; }
    if (replay_cases[id].call == NULL) { ++s->skipped; return 1; }
    return replay_result(s,f,id,status);
}
static unsigned replay(HMODULE dll, const char *path) {
    FILE *stream=fopen(path,"r"); if (stream == NULL) { (void)fprintf(stderr,"Missing results file: %s\n",path); return 1; }
    ReplayState state={.input={.dll=dll}}; char line[65536];
    while (fgets(line,sizeof(line),stream) != NULL) { if (!replay_line(&state,line)) { if (state.diffs<10) { (void)fprintf(stderr,"Replay difference at R line %u\n",state.total); } ++state.diffs; } }
    if (ferror(stream) || !state.ended || state.end_count != state.total) { ++state.diffs; } (void)fclose(stream);
    for (unsigned id=0; id<54; ++id) {
        if (replay_cases[id].call == NULL) { continue; }
        if (!listed_udf(replay_cases[id].name) || state.seen[id] == 0) { (void)fprintf(stderr,"Missing UDF or valid replay: rm_paraxial_%s\n",replay_cases[id].name); ++state.diffs; }
    }
    (void)printf("XLL replay: %u registered f64 rows, %u unregistered f64 rows, %u differences\n",state.rows,state.skipped,state.diffs); return state.diffs;
}
