/* Optional uncertainty interface of ricemath-paraxial. Handwritten; the plain header is generated. */
#ifndef RICEMATH_PARAXIAL_UNCERTAIN_H
#define RICEMATH_PARAXIAL_UNCERTAIN_H
#include "ricemath_paraxial.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Frozen layout. A measured input is { value, std_dev } in this order; a measured output is
 * { value, std_dev, int32_t note } and note is always the last member. Each precision has its own
 * guard, so another header may define the same types: whichever header comes first defines them.
 * A caller MUST inspect note after every call: 0 means no report; otherwise
 * note = kind + 256 * (zero-based input position + 1) with kind 1 near_limit or 2 unavailable.
 * Decode with rm_paraxial_note_text. Notes are not errors: no status number is added.
 */
#define RM_PARAXIAL_NOTE_NONE 0
#define RM_PARAXIAL_NOTE_NEAR_LIMIT 1
#define RM_PARAXIAL_NOTE_UNAVAILABLE 2
#ifndef RICEMATH_MEASURED_F64_DEFINED
#define RICEMATH_MEASURED_F64_DEFINED
typedef struct rm_measured { double value; double std_dev; } rm_measured;
typedef struct rm_measured_out { double value; double std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RICEMATH_MEASURED_F32_DEFINED
#define RICEMATH_MEASURED_F32_DEFINED
typedef struct rm_measured_f32 { float value; float std_dev; } rm_measured_f32;
typedef struct rm_measured_out_f32 { float value; float std_dev; int32_t note; } rm_measured_out_f32;
#endif
/* Real-valued record inputs have measured fields, in the field order of the plain record. */
typedef struct rm_paraxial_measured_ray_matrix { rm_measured a; rm_measured b; rm_measured c; rm_measured d; } rm_paraxial_measured_ray_matrix;
typedef struct rm_paraxial_measured_complex { rm_measured re; rm_measured im; } rm_paraxial_measured_complex;
typedef struct rm_paraxial_measured_ray { rm_measured height; rm_measured slope; } rm_paraxial_measured_ray;
typedef struct rm_paraxial_measured_waist { rm_measured radius; rm_measured position; } rm_paraxial_measured_waist;
typedef struct rm_paraxial_measured_seidel_sums { rm_measured spherical; rm_measured coma; rm_measured astigmatism; rm_measured petzval; rm_measured distortion; } rm_paraxial_measured_seidel_sums;
/* Record outputs have one rm_measured_out per field, in the field order of the plain record. */
typedef struct rm_paraxial_measured_out_ray_matrix { rm_measured_out a; rm_measured_out b; rm_measured_out c; rm_measured_out d; } rm_paraxial_measured_out_ray_matrix;
typedef struct rm_paraxial_measured_out_complex { rm_measured_out re; rm_measured_out im; } rm_paraxial_measured_out_complex;
typedef struct rm_paraxial_measured_out_ray { rm_measured_out height; rm_measured_out slope; } rm_paraxial_measured_out_ray;
typedef struct rm_paraxial_measured_out_waist { rm_measured_out radius; rm_measured_out position; } rm_paraxial_measured_out_waist;
typedef struct rm_paraxial_measured_out_image { rm_measured_out distance; rm_measured_out magnification; } rm_paraxial_measured_out_image;
typedef struct rm_paraxial_measured_out_pair { rm_measured_out first; rm_measured_out second; } rm_paraxial_measured_out_pair;
typedef struct rm_paraxial_measured_out_seidel_sums { rm_measured_out spherical; rm_measured_out coma; rm_measured_out astigmatism; rm_measured_out petzval; rm_measured_out distortion; } rm_paraxial_measured_out_seidel_sums;
typedef struct rm_paraxial_measured_out_cardinal_points { rm_measured_out power; rm_measured_out front_focal_point; rm_measured_out back_focal_point; rm_measured_out front_principal_point; rm_measured_out back_principal_point; rm_measured_out front_nodal_point; rm_measured_out back_nodal_point; } rm_paraxial_measured_out_cardinal_points;
/* Double-precision measured calls. Status 0 is success: inspect every note. A nonzero status leaves
 * every output buffer unchanged. A negative, infinite or NaN std_dev gives status 1 plus 256 times the
 * one-based input position and names std_dev in the detail. A jump that leaves no output gives status 2.
 * _propagate: values and std_dev hold the real inputs in plain order (integer arguments follow corr);
 * corr is NULL for identity; out_grad is optional and row-major, output by input. */
/* Free propagation matrix with measured distance. */
int32_t rm_paraxial_propagation_u(rm_measured distance, rm_paraxial_measured_out_ray_matrix *out, rm_paraxial_error_detail *detail);
/* Same with values[1], std_dev[1], corr (NULL or row-major 1x1), out_grad (NULL or 4x1, output by input). */
int32_t rm_paraxial_propagation_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray_matrix *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Thin lens matrix with measured focal length. */
int32_t rm_paraxial_thin_lens_u(rm_measured focal_length, rm_paraxial_measured_out_ray_matrix *out, rm_paraxial_error_detail *detail);
/* Same with values[1], std_dev[1], corr (NULL or row-major 1x1), out_grad (NULL or 4x1, output by input). */
int32_t rm_paraxial_thin_lens_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray_matrix *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Curved mirror matrix with measured curvature. */
int32_t rm_paraxial_curved_mirror_u(rm_measured curvature, rm_paraxial_measured_out_ray_matrix *out, rm_paraxial_error_detail *detail);
/* Same with values[1], std_dev[1], corr (NULL or row-major 1x1), out_grad (NULL or 4x1, output by input). */
int32_t rm_paraxial_curved_mirror_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray_matrix *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Refracting interface matrix with measured inputs. */
int32_t rm_paraxial_curved_interface_u(rm_measured curvature, rm_measured index_before, rm_measured index_after, rm_paraxial_measured_out_ray_matrix *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 4x3, output by input). */
int32_t rm_paraxial_curved_interface_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray_matrix *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Graded-index medium matrix with measured inputs. */
int32_t rm_paraxial_grin_medium_u(rm_measured length, rm_measured gradient, rm_paraxial_measured_out_ray_matrix *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 4x2, output by input). */
int32_t rm_paraxial_grin_medium_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray_matrix *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Real ray after a straight path, measured inputs. */
int32_t rm_paraxial_real_transfer_u(rm_measured distance, const rm_paraxial_measured_ray *ray, rm_paraxial_measured_out_ray *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 2x3, output by input). */
int32_t rm_paraxial_real_transfer_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Refracted real ray, measured inputs. */
int32_t rm_paraxial_real_refract_u(rm_measured curvature, rm_measured index_before, rm_measured index_after, const rm_paraxial_measured_ray *ray, rm_paraxial_measured_out_ray *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 2x5, output by input). */
int32_t rm_paraxial_real_refract_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Rayleigh range with measured inputs. */
int32_t rm_paraxial_rayleigh_range_u(rm_measured waist_radius, rm_measured wavelength, rm_measured index, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_rayleigh_range_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Beam radius with measured inputs. */
int32_t rm_paraxial_beam_radius_u(rm_measured waist_radius, rm_measured rayleigh_range, rm_measured z, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_beam_radius_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Wavefront curvature with measured inputs. */
int32_t rm_paraxial_wavefront_curvature_u(rm_measured rayleigh_range, rm_measured z, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_wavefront_curvature_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Gouy phase with measured inputs. */
int32_t rm_paraxial_gouy_phase_u(rm_measured rayleigh_range, rm_measured z, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_gouy_phase_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Divergence half-angle with measured inputs. */
int32_t rm_paraxial_divergence_half_angle_u(rm_measured waist_radius, rm_measured wavelength, rm_measured index, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_divergence_half_angle_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Waist from beam radius and curvature, measured inputs. */
int32_t rm_paraxial_waist_from_beam_u(rm_measured beam_radius, rm_measured curvature, rm_measured wavelength, rm_measured index, rm_paraxial_measured_out_waist *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 2x4, output by input). */
int32_t rm_paraxial_waist_from_beam_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_waist *out, double *out_grad, rm_paraxial_error_detail *detail);
/* M-squared Rayleigh range with measured inputs. */
int32_t rm_paraxial_rayleigh_range_m2_u(rm_measured waist_radius, rm_measured wavelength, rm_measured index, rm_measured m2, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_rayleigh_range_m2_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* M-squared divergence half-angle with measured inputs. */
int32_t rm_paraxial_divergence_half_angle_m2_u(rm_measured waist_radius, rm_measured wavelength, rm_measured index, rm_measured m2, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_divergence_half_angle_m2_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Hermite-Gauss Gouy phase with measured inputs; orders are exact. */
int32_t rm_paraxial_gouy_phase_hermite_gauss_u(rm_measured rayleigh_range, rm_measured z, uint32_t m, uint32_t n, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_gouy_phase_hermite_gauss_propagate(const double *values, const double *std_dev, const double *corr, uint32_t m, uint32_t n, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Laguerre-Gauss Gouy phase with measured inputs; orders are exact. */
int32_t rm_paraxial_gouy_phase_laguerre_gauss_u(rm_measured rayleigh_range, rm_measured z, uint32_t p, int32_t l, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_gouy_phase_laguerre_gauss_propagate(const double *values, const double *std_dev, const double *corr, uint32_t p, int32_t l, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Output waist with measured inputs. */
int32_t rm_paraxial_waist_after_system_u(const rm_paraxial_measured_ray_matrix *m, const rm_paraxial_measured_waist *waist, rm_measured wavelength, rm_measured index_in, rm_measured index_out, rm_paraxial_measured_out_waist *out, rm_paraxial_error_detail *detail);
/* Same with values[9], std_dev[9], corr (NULL or row-major 9x9), out_grad (NULL or 2x9, output by input). */
int32_t rm_paraxial_waist_after_system_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_waist *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Mode matching distances with measured inputs. */
int32_t rm_paraxial_mode_matching_distances_u(rm_measured waist_in, rm_measured waist_out, rm_measured focal_length, rm_measured wavelength, rm_measured index, rm_measured_out *out_distance_in, rm_measured_out *out_distance_out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 2x5, output by input). */
int32_t rm_paraxial_mode_matching_distances_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out_distance_in, rm_measured_out *out_distance_out, double *out_grad, rm_paraxial_error_detail *detail);
/* System image with measured inputs. */
int32_t rm_paraxial_system_image_u(const rm_paraxial_measured_ray_matrix *m, rm_measured object_distance, rm_paraxial_measured_out_image *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 2x5, output by input). */
int32_t rm_paraxial_system_image_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_image *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Cardinal points with measured inputs. */
int32_t rm_paraxial_cardinal_points_u(const rm_paraxial_measured_ray_matrix *m, rm_measured index_in, rm_measured index_out, rm_paraxial_measured_out_cardinal_points *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 7x6, output by input). */
int32_t rm_paraxial_cardinal_points_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_cardinal_points *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Matrix from cardinal points with measured inputs. */
int32_t rm_paraxial_matrix_from_cardinal_u(rm_measured power, rm_measured front_principal_point, rm_measured back_principal_point, rm_measured index_in, rm_measured index_out, rm_paraxial_measured_out_ray_matrix *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 4x5, output by input). */
int32_t rm_paraxial_matrix_from_cardinal_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray_matrix *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Cavity g parameter with measured inputs. */
int32_t rm_paraxial_g_parameter_u(rm_measured length, rm_measured curvature, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_g_parameter_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* One-pass cavity Gouy phase with measured inputs. */
int32_t rm_paraxial_gouy_phase_one_pass_u(rm_measured length, rm_measured curvature_1, rm_measured curvature_2, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_gouy_phase_one_pass_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Cavity waist with measured inputs. */
int32_t rm_paraxial_cavity_waist_u(rm_measured length, rm_measured curvature_1, rm_measured curvature_2, rm_measured wavelength, rm_paraxial_measured_out_waist *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 2x4, output by input). */
int32_t rm_paraxial_cavity_waist_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_waist *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Mirror spot radii with measured inputs. */
int32_t rm_paraxial_mirror_spot_radii_u(rm_measured length, rm_measured curvature_1, rm_measured curvature_2, rm_measured wavelength, rm_measured_out *out_mirror_1, rm_measured_out *out_mirror_2, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 2x4, output by input). */
int32_t rm_paraxial_mirror_spot_radii_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out_mirror_1, rm_measured_out *out_mirror_2, double *out_grad, rm_paraxial_error_detail *detail);
/* Thick lens matrix with measured inputs. */
int32_t rm_paraxial_thick_lens_matrix_u(rm_measured curvature_1, rm_measured curvature_2, rm_measured thickness, rm_measured lens_index, rm_measured medium_index, rm_paraxial_measured_out_ray_matrix *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 4x5, output by input). */
int32_t rm_paraxial_thick_lens_matrix_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray_matrix *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Thick lens focal length with measured inputs. */
int32_t rm_paraxial_thick_lens_focal_length_u(rm_measured curvature_1, rm_measured curvature_2, rm_measured thickness, rm_measured lens_index, rm_measured medium_index, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 1x5, output by input). */
int32_t rm_paraxial_thick_lens_focal_length_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Thin lens image with measured inputs. */
int32_t rm_paraxial_thin_lens_image_u(rm_measured focal_length, rm_measured object_distance, rm_paraxial_measured_out_image *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 2x2, output by input). */
int32_t rm_paraxial_thin_lens_image_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_image *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Abbe number with measured inputs. */
int32_t rm_paraxial_abbe_number_u(rm_measured index_d, rm_measured index_f, rm_measured index_c, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_abbe_number_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Partial dispersion with measured inputs. */
int32_t rm_paraxial_partial_dispersion_u(rm_measured index_short, rm_measured index_long, rm_measured index_f, rm_measured index_c, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_partial_dispersion_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Axial colour with measured inputs. */
int32_t rm_paraxial_axial_colour_u(rm_measured focal_length, rm_measured abbe, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_axial_colour_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Achromat powers with measured inputs. */
int32_t rm_paraxial_achromat_powers_u(rm_measured power, rm_measured abbe_1, rm_measured abbe_2, rm_measured_out *out_power_1, rm_measured_out *out_power_2, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 2x3, output by input). */
int32_t rm_paraxial_achromat_powers_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out_power_1, rm_measured_out *out_power_2, double *out_grad, rm_paraxial_error_detail *detail);
/* Secondary spectrum with measured inputs. */
int32_t rm_paraxial_secondary_spectrum_u(rm_measured focal_length, rm_measured partial_1, rm_measured abbe_1, rm_measured partial_2, rm_measured abbe_2, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 1x5, output by input). */
int32_t rm_paraxial_secondary_spectrum_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Surface Seidel sums with measured inputs. */
int32_t rm_paraxial_surface_seidel_u(rm_measured curvature, rm_measured index_before, rm_measured index_after, const rm_paraxial_measured_ray *marginal, const rm_paraxial_measured_ray *chief, rm_paraxial_measured_out_seidel_sums *out, rm_paraxial_error_detail *detail);
/* Same with values[7], std_dev[7], corr (NULL or row-major 7x7), out_grad (NULL or 5x7, output by input). */
int32_t rm_paraxial_surface_seidel_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_seidel_sums *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Stop-shifted Seidel sums with measured inputs. */
int32_t rm_paraxial_stop_shift_seidel_u(const rm_paraxial_measured_seidel_sums *sums, rm_measured e, rm_paraxial_measured_out_seidel_sums *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 5x6, output by input). */
int32_t rm_paraxial_stop_shift_seidel_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_seidel_sums *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Thin lens Seidel sums with measured inputs. */
int32_t rm_paraxial_thin_lens_seidel_u(rm_measured power, rm_measured lens_index, rm_measured shape, rm_measured position, rm_measured height, rm_measured lagrange, rm_paraxial_measured_out_seidel_sums *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 5x6, output by input). */
int32_t rm_paraxial_thin_lens_seidel_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_seidel_sums *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Best-form shape with measured inputs. */
int32_t rm_paraxial_best_form_shape_u(rm_measured lens_index, rm_measured position, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_best_form_shape_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Return static NUL-terminated text for a note; do not free. Unknown kinds give "unknown note". */
const char *rm_paraxial_note_text(int32_t note);
/* Compose matrices with measured elements. */
int32_t rm_paraxial_compose_u(const rm_paraxial_measured_ray_matrix *second, const rm_paraxial_measured_ray_matrix *first, rm_paraxial_measured_out_ray_matrix *out, rm_paraxial_error_detail *detail);
/* Same with values[8], std_dev[8], corr (NULL or row-major 8x8), out_grad (NULL or 4x8, output by input). */
int32_t rm_paraxial_compose_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray_matrix *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Trace a ray with measured matrix and ray. */
int32_t rm_paraxial_trace_ray_u(const rm_paraxial_measured_ray_matrix *m, const rm_paraxial_measured_ray *ray, rm_paraxial_measured_out_ray *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 2x6, output by input). */
int32_t rm_paraxial_trace_ray_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_ray *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Determinant of a ray matrix with measured elements. */
int32_t rm_paraxial_determinant_u(const rm_paraxial_measured_ray_matrix *m, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_determinant_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Matrix power with measured elements; the power is exact. */
int32_t rm_paraxial_matrix_power_u(const rm_paraxial_measured_ray_matrix *m, uint32_t n, rm_paraxial_measured_out_ray_matrix *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 4x4, output by input). */
int32_t rm_paraxial_matrix_power_propagate(const double *values, const double *std_dev, const double *corr, uint32_t n, rm_paraxial_measured_out_ray_matrix *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Transform q with measured matrix and q. */
int32_t rm_paraxial_transform_q_u(const rm_paraxial_measured_ray_matrix *m, const rm_paraxial_measured_complex *q, rm_paraxial_measured_out_complex *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 2x6, output by input). */
int32_t rm_paraxial_transform_q_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_complex *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Mode overlap with measured q parameters. */
int32_t rm_paraxial_mode_overlap_u(const rm_paraxial_measured_complex *q1, const rm_paraxial_measured_complex *q2, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_mode_overlap_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Round-trip q with measured matrix. */
int32_t rm_paraxial_round_trip_q_u(const rm_paraxial_measured_ray_matrix *m, rm_paraxial_measured_out_complex *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 2x4, output by input). */
int32_t rm_paraxial_round_trip_q_propagate(const double *values, const double *std_dev, const double *corr, rm_paraxial_measured_out_complex *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Round-trip Gouy phase with measured matrix. */
int32_t rm_paraxial_round_trip_gouy_u(const rm_paraxial_measured_ray_matrix *m, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_round_trip_gouy_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Round-trip stability with measured matrix. */
int32_t rm_paraxial_round_trip_stability_u(const rm_paraxial_measured_ray_matrix *m, rm_measured_out *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_round_trip_stability_propagate(const double *values, const double *std_dev, const double *corr, rm_measured_out *out, double *out_grad, rm_paraxial_error_detail *detail);
/* Single-precision records, in the field order of the plain f32 record. */
typedef struct rm_paraxial_measured_ray_matrix_f32 { rm_measured_f32 a; rm_measured_f32 b; rm_measured_f32 c; rm_measured_f32 d; } rm_paraxial_measured_ray_matrix_f32;
typedef struct rm_paraxial_measured_complex_f32 { rm_measured_f32 re; rm_measured_f32 im; } rm_paraxial_measured_complex_f32;
typedef struct rm_paraxial_measured_ray_f32 { rm_measured_f32 height; rm_measured_f32 slope; } rm_paraxial_measured_ray_f32;
typedef struct rm_paraxial_measured_waist_f32 { rm_measured_f32 radius; rm_measured_f32 position; } rm_paraxial_measured_waist_f32;
typedef struct rm_paraxial_measured_seidel_sums_f32 { rm_measured_f32 spherical; rm_measured_f32 coma; rm_measured_f32 astigmatism; rm_measured_f32 petzval; rm_measured_f32 distortion; } rm_paraxial_measured_seidel_sums_f32;
typedef struct rm_paraxial_measured_out_ray_matrix_f32 { rm_measured_out_f32 a; rm_measured_out_f32 b; rm_measured_out_f32 c; rm_measured_out_f32 d; } rm_paraxial_measured_out_ray_matrix_f32;
typedef struct rm_paraxial_measured_out_complex_f32 { rm_measured_out_f32 re; rm_measured_out_f32 im; } rm_paraxial_measured_out_complex_f32;
typedef struct rm_paraxial_measured_out_ray_f32 { rm_measured_out_f32 height; rm_measured_out_f32 slope; } rm_paraxial_measured_out_ray_f32;
typedef struct rm_paraxial_measured_out_waist_f32 { rm_measured_out_f32 radius; rm_measured_out_f32 position; } rm_paraxial_measured_out_waist_f32;
typedef struct rm_paraxial_measured_out_image_f32 { rm_measured_out_f32 distance; rm_measured_out_f32 magnification; } rm_paraxial_measured_out_image_f32;
typedef struct rm_paraxial_measured_out_pair_f32 { rm_measured_out_f32 first; rm_measured_out_f32 second; } rm_paraxial_measured_out_pair_f32;
typedef struct rm_paraxial_measured_out_seidel_sums_f32 { rm_measured_out_f32 spherical; rm_measured_out_f32 coma; rm_measured_out_f32 astigmatism; rm_measured_out_f32 petzval; rm_measured_out_f32 distortion; } rm_paraxial_measured_out_seidel_sums_f32;
typedef struct rm_paraxial_measured_out_cardinal_points_f32 { rm_measured_out_f32 power; rm_measured_out_f32 front_focal_point; rm_measured_out_f32 back_focal_point; rm_measured_out_f32 front_principal_point; rm_measured_out_f32 back_principal_point; rm_measured_out_f32 front_nodal_point; rm_measured_out_f32 back_nodal_point; } rm_paraxial_measured_out_cardinal_points_f32;
/* Single-precision measured calls. Status 0 is success: inspect every note. A nonzero status leaves
 * every output buffer unchanged. A negative, infinite or NaN std_dev gives status 1 plus 256 times the
 * one-based input position and names std_dev in the detail. A jump that leaves no output gives status 2.
 * _propagate: values and std_dev hold the real inputs in plain order (integer arguments follow corr);
 * corr is NULL for identity; out_grad is optional and row-major, output by input. */
/* Free propagation matrix with measured distance. */
int32_t rm_paraxial_propagation_f32_u(rm_measured_f32 distance, rm_paraxial_measured_out_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[1], std_dev[1], corr (NULL or row-major 1x1), out_grad (NULL or 4x1, output by input). */
int32_t rm_paraxial_propagation_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_matrix_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Thin lens matrix with measured focal length. */
int32_t rm_paraxial_thin_lens_f32_u(rm_measured_f32 focal_length, rm_paraxial_measured_out_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[1], std_dev[1], corr (NULL or row-major 1x1), out_grad (NULL or 4x1, output by input). */
int32_t rm_paraxial_thin_lens_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_matrix_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Curved mirror matrix with measured curvature. */
int32_t rm_paraxial_curved_mirror_f32_u(rm_measured_f32 curvature, rm_paraxial_measured_out_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[1], std_dev[1], corr (NULL or row-major 1x1), out_grad (NULL or 4x1, output by input). */
int32_t rm_paraxial_curved_mirror_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_matrix_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Refracting interface matrix with measured inputs. */
int32_t rm_paraxial_curved_interface_f32_u(rm_measured_f32 curvature, rm_measured_f32 index_before, rm_measured_f32 index_after, rm_paraxial_measured_out_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 4x3, output by input). */
int32_t rm_paraxial_curved_interface_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_matrix_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Graded-index medium matrix with measured inputs. */
int32_t rm_paraxial_grin_medium_f32_u(rm_measured_f32 length, rm_measured_f32 gradient, rm_paraxial_measured_out_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 4x2, output by input). */
int32_t rm_paraxial_grin_medium_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_matrix_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Real ray after a straight path, measured inputs. */
int32_t rm_paraxial_real_transfer_f32_u(rm_measured_f32 distance, const rm_paraxial_measured_ray_f32 *ray, rm_paraxial_measured_out_ray_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 2x3, output by input). */
int32_t rm_paraxial_real_transfer_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Refracted real ray, measured inputs. */
int32_t rm_paraxial_real_refract_f32_u(rm_measured_f32 curvature, rm_measured_f32 index_before, rm_measured_f32 index_after, const rm_paraxial_measured_ray_f32 *ray, rm_paraxial_measured_out_ray_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 2x5, output by input). */
int32_t rm_paraxial_real_refract_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Rayleigh range with measured inputs. */
int32_t rm_paraxial_rayleigh_range_f32_u(rm_measured_f32 waist_radius, rm_measured_f32 wavelength, rm_measured_f32 index, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_rayleigh_range_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Beam radius with measured inputs. */
int32_t rm_paraxial_beam_radius_f32_u(rm_measured_f32 waist_radius, rm_measured_f32 rayleigh_range, rm_measured_f32 z, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_beam_radius_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Wavefront curvature with measured inputs. */
int32_t rm_paraxial_wavefront_curvature_f32_u(rm_measured_f32 rayleigh_range, rm_measured_f32 z, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_wavefront_curvature_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Gouy phase with measured inputs. */
int32_t rm_paraxial_gouy_phase_f32_u(rm_measured_f32 rayleigh_range, rm_measured_f32 z, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_gouy_phase_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Divergence half-angle with measured inputs. */
int32_t rm_paraxial_divergence_half_angle_f32_u(rm_measured_f32 waist_radius, rm_measured_f32 wavelength, rm_measured_f32 index, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_divergence_half_angle_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Waist from beam radius and curvature, measured inputs. */
int32_t rm_paraxial_waist_from_beam_f32_u(rm_measured_f32 beam_radius, rm_measured_f32 curvature, rm_measured_f32 wavelength, rm_measured_f32 index, rm_paraxial_measured_out_waist_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 2x4, output by input). */
int32_t rm_paraxial_waist_from_beam_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_waist_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* M-squared Rayleigh range with measured inputs. */
int32_t rm_paraxial_rayleigh_range_m2_f32_u(rm_measured_f32 waist_radius, rm_measured_f32 wavelength, rm_measured_f32 index, rm_measured_f32 m2, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_rayleigh_range_m2_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* M-squared divergence half-angle with measured inputs. */
int32_t rm_paraxial_divergence_half_angle_m2_f32_u(rm_measured_f32 waist_radius, rm_measured_f32 wavelength, rm_measured_f32 index, rm_measured_f32 m2, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_divergence_half_angle_m2_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Hermite-Gauss Gouy phase with measured inputs; orders are exact. */
int32_t rm_paraxial_gouy_phase_hermite_gauss_f32_u(rm_measured_f32 rayleigh_range, rm_measured_f32 z, uint32_t m, uint32_t n, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_gouy_phase_hermite_gauss_f32_propagate(const float *values, const float *std_dev, const float *corr, uint32_t m, uint32_t n, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Laguerre-Gauss Gouy phase with measured inputs; orders are exact. */
int32_t rm_paraxial_gouy_phase_laguerre_gauss_f32_u(rm_measured_f32 rayleigh_range, rm_measured_f32 z, uint32_t p, int32_t l, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_gouy_phase_laguerre_gauss_f32_propagate(const float *values, const float *std_dev, const float *corr, uint32_t p, int32_t l, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Output waist with measured inputs. */
int32_t rm_paraxial_waist_after_system_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, const rm_paraxial_measured_waist_f32 *waist, rm_measured_f32 wavelength, rm_measured_f32 index_in, rm_measured_f32 index_out, rm_paraxial_measured_out_waist_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[9], std_dev[9], corr (NULL or row-major 9x9), out_grad (NULL or 2x9, output by input). */
int32_t rm_paraxial_waist_after_system_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_waist_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Mode matching distances with measured inputs. */
int32_t rm_paraxial_mode_matching_distances_f32_u(rm_measured_f32 waist_in, rm_measured_f32 waist_out, rm_measured_f32 focal_length, rm_measured_f32 wavelength, rm_measured_f32 index, rm_measured_out_f32 *out_distance_in, rm_measured_out_f32 *out_distance_out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 2x5, output by input). */
int32_t rm_paraxial_mode_matching_distances_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out_distance_in, rm_measured_out_f32 *out_distance_out, float *out_grad, rm_paraxial_error_detail *detail);
/* System image with measured inputs. */
int32_t rm_paraxial_system_image_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, rm_measured_f32 object_distance, rm_paraxial_measured_out_image_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 2x5, output by input). */
int32_t rm_paraxial_system_image_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_image_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Cardinal points with measured inputs. */
int32_t rm_paraxial_cardinal_points_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, rm_measured_f32 index_in, rm_measured_f32 index_out, rm_paraxial_measured_out_cardinal_points_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 7x6, output by input). */
int32_t rm_paraxial_cardinal_points_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_cardinal_points_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Matrix from cardinal points with measured inputs. */
int32_t rm_paraxial_matrix_from_cardinal_f32_u(rm_measured_f32 power, rm_measured_f32 front_principal_point, rm_measured_f32 back_principal_point, rm_measured_f32 index_in, rm_measured_f32 index_out, rm_paraxial_measured_out_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 4x5, output by input). */
int32_t rm_paraxial_matrix_from_cardinal_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_matrix_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Cavity g parameter with measured inputs. */
int32_t rm_paraxial_g_parameter_f32_u(rm_measured_f32 length, rm_measured_f32 curvature, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_g_parameter_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* One-pass cavity Gouy phase with measured inputs. */
int32_t rm_paraxial_gouy_phase_one_pass_f32_u(rm_measured_f32 length, rm_measured_f32 curvature_1, rm_measured_f32 curvature_2, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_gouy_phase_one_pass_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Cavity waist with measured inputs. */
int32_t rm_paraxial_cavity_waist_f32_u(rm_measured_f32 length, rm_measured_f32 curvature_1, rm_measured_f32 curvature_2, rm_measured_f32 wavelength, rm_paraxial_measured_out_waist_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 2x4, output by input). */
int32_t rm_paraxial_cavity_waist_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_waist_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Mirror spot radii with measured inputs. */
int32_t rm_paraxial_mirror_spot_radii_f32_u(rm_measured_f32 length, rm_measured_f32 curvature_1, rm_measured_f32 curvature_2, rm_measured_f32 wavelength, rm_measured_out_f32 *out_mirror_1, rm_measured_out_f32 *out_mirror_2, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 2x4, output by input). */
int32_t rm_paraxial_mirror_spot_radii_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out_mirror_1, rm_measured_out_f32 *out_mirror_2, float *out_grad, rm_paraxial_error_detail *detail);
/* Thick lens matrix with measured inputs. */
int32_t rm_paraxial_thick_lens_matrix_f32_u(rm_measured_f32 curvature_1, rm_measured_f32 curvature_2, rm_measured_f32 thickness, rm_measured_f32 lens_index, rm_measured_f32 medium_index, rm_paraxial_measured_out_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 4x5, output by input). */
int32_t rm_paraxial_thick_lens_matrix_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_matrix_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Thick lens focal length with measured inputs. */
int32_t rm_paraxial_thick_lens_focal_length_f32_u(rm_measured_f32 curvature_1, rm_measured_f32 curvature_2, rm_measured_f32 thickness, rm_measured_f32 lens_index, rm_measured_f32 medium_index, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 1x5, output by input). */
int32_t rm_paraxial_thick_lens_focal_length_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Thin lens image with measured inputs. */
int32_t rm_paraxial_thin_lens_image_f32_u(rm_measured_f32 focal_length, rm_measured_f32 object_distance, rm_paraxial_measured_out_image_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 2x2, output by input). */
int32_t rm_paraxial_thin_lens_image_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_image_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Abbe number with measured inputs. */
int32_t rm_paraxial_abbe_number_f32_u(rm_measured_f32 index_d, rm_measured_f32 index_f, rm_measured_f32 index_c, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 1x3, output by input). */
int32_t rm_paraxial_abbe_number_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Partial dispersion with measured inputs. */
int32_t rm_paraxial_partial_dispersion_f32_u(rm_measured_f32 index_short, rm_measured_f32 index_long, rm_measured_f32 index_f, rm_measured_f32 index_c, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_partial_dispersion_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Axial colour with measured inputs. */
int32_t rm_paraxial_axial_colour_f32_u(rm_measured_f32 focal_length, rm_measured_f32 abbe, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_axial_colour_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Achromat powers with measured inputs. */
int32_t rm_paraxial_achromat_powers_f32_u(rm_measured_f32 power, rm_measured_f32 abbe_1, rm_measured_f32 abbe_2, rm_measured_out_f32 *out_power_1, rm_measured_out_f32 *out_power_2, rm_paraxial_error_detail *detail);
/* Same with values[3], std_dev[3], corr (NULL or row-major 3x3), out_grad (NULL or 2x3, output by input). */
int32_t rm_paraxial_achromat_powers_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out_power_1, rm_measured_out_f32 *out_power_2, float *out_grad, rm_paraxial_error_detail *detail);
/* Secondary spectrum with measured inputs. */
int32_t rm_paraxial_secondary_spectrum_f32_u(rm_measured_f32 focal_length, rm_measured_f32 partial_1, rm_measured_f32 abbe_1, rm_measured_f32 partial_2, rm_measured_f32 abbe_2, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[5], std_dev[5], corr (NULL or row-major 5x5), out_grad (NULL or 1x5, output by input). */
int32_t rm_paraxial_secondary_spectrum_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Surface Seidel sums with measured inputs. */
int32_t rm_paraxial_surface_seidel_f32_u(rm_measured_f32 curvature, rm_measured_f32 index_before, rm_measured_f32 index_after, const rm_paraxial_measured_ray_f32 *marginal, const rm_paraxial_measured_ray_f32 *chief, rm_paraxial_measured_out_seidel_sums_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[7], std_dev[7], corr (NULL or row-major 7x7), out_grad (NULL or 5x7, output by input). */
int32_t rm_paraxial_surface_seidel_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_seidel_sums_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Stop-shifted Seidel sums with measured inputs. */
int32_t rm_paraxial_stop_shift_seidel_f32_u(const rm_paraxial_measured_seidel_sums_f32 *sums, rm_measured_f32 e, rm_paraxial_measured_out_seidel_sums_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 5x6, output by input). */
int32_t rm_paraxial_stop_shift_seidel_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_seidel_sums_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Thin lens Seidel sums with measured inputs. */
int32_t rm_paraxial_thin_lens_seidel_f32_u(rm_measured_f32 power, rm_measured_f32 lens_index, rm_measured_f32 shape, rm_measured_f32 position, rm_measured_f32 height, rm_measured_f32 lagrange, rm_paraxial_measured_out_seidel_sums_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 5x6, output by input). */
int32_t rm_paraxial_thin_lens_seidel_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_seidel_sums_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Best-form shape with measured inputs. */
int32_t rm_paraxial_best_form_shape_f32_u(rm_measured_f32 lens_index, rm_measured_f32 position, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[2], std_dev[2], corr (NULL or row-major 2x2), out_grad (NULL or 1x2, output by input). */
int32_t rm_paraxial_best_form_shape_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Return static NUL-terminated text for a note; do not free. Unknown kinds give "unknown note". */
const char *rm_paraxial_note_text(int32_t note);
/* Compose matrices with measured elements. */
int32_t rm_paraxial_compose_f32_u(const rm_paraxial_measured_ray_matrix_f32 *second, const rm_paraxial_measured_ray_matrix_f32 *first, rm_paraxial_measured_out_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[8], std_dev[8], corr (NULL or row-major 8x8), out_grad (NULL or 4x8, output by input). */
int32_t rm_paraxial_compose_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_matrix_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Trace a ray with measured matrix and ray. */
int32_t rm_paraxial_trace_ray_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, const rm_paraxial_measured_ray_f32 *ray, rm_paraxial_measured_out_ray_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 2x6, output by input). */
int32_t rm_paraxial_trace_ray_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_ray_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Determinant of a ray matrix with measured elements. */
int32_t rm_paraxial_determinant_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_determinant_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Matrix power with measured elements; the power is exact. */
int32_t rm_paraxial_matrix_power_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, uint32_t n, rm_paraxial_measured_out_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 4x4, output by input). */
int32_t rm_paraxial_matrix_power_f32_propagate(const float *values, const float *std_dev, const float *corr, uint32_t n, rm_paraxial_measured_out_ray_matrix_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Transform q with measured matrix and q. */
int32_t rm_paraxial_transform_q_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, const rm_paraxial_measured_complex_f32 *q, rm_paraxial_measured_out_complex_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[6], std_dev[6], corr (NULL or row-major 6x6), out_grad (NULL or 2x6, output by input). */
int32_t rm_paraxial_transform_q_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_complex_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Mode overlap with measured q parameters. */
int32_t rm_paraxial_mode_overlap_f32_u(const rm_paraxial_measured_complex_f32 *q1, const rm_paraxial_measured_complex_f32 *q2, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_mode_overlap_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Round-trip q with measured matrix. */
int32_t rm_paraxial_round_trip_q_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, rm_paraxial_measured_out_complex_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 2x4, output by input). */
int32_t rm_paraxial_round_trip_q_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_paraxial_measured_out_complex_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Round-trip Gouy phase with measured matrix. */
int32_t rm_paraxial_round_trip_gouy_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_round_trip_gouy_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
/* Round-trip stability with measured matrix. */
int32_t rm_paraxial_round_trip_stability_f32_u(const rm_paraxial_measured_ray_matrix_f32 *m, rm_measured_out_f32 *out, rm_paraxial_error_detail *detail);
/* Same with values[4], std_dev[4], corr (NULL or row-major 4x4), out_grad (NULL or 1x4, output by input). */
int32_t rm_paraxial_round_trip_stability_f32_propagate(const float *values, const float *std_dev, const float *corr, rm_measured_out_f32 *out, float *out_grad, rm_paraxial_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
