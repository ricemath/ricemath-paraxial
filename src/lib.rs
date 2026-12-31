//! Paraxial optics for `f32` and `f64`: ray transfer (ABCD) matrices, Gaussian beams and the
//! q law, two-mirror resonators, thick and thin lenses, cardinal points and the Seidel
//! aberration sums of a surface.
//!
//! The ray transfer matrices of free propagation, a thin lens, a curved mirror and a refracting
//! surface, their products and the trace of a ray; the Rayleigh range, beam radius, wavefront
//! curvature, Gouy phase and far-field angle of a Gaussian beam, and its waist from the beam at a
//! plane; the transform of the beam parameter `q` by a matrix and the waist after a system; the
//! stability, mode waist, mirror spot radii and Gouy phase of a two-mirror cavity; the matrix and
//! focal length of a thick lens and the image of a thin lens; the power, focal, principal and
//! nodal points of a system; and the five Seidel sums of a spherical surface. Every function
//! returns a value or an [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! Conventions: light travels in the direction of increasing `z`; a ray is its height and its
//! slope in the medium (not the reduced slope), so a matrix from index `n1` to index `n2` has the
//! determinant `n1 / n2`; a curvature is `1 / R` (0 for a flat surface); lengths are in one unit
//! of the caller; a wavelength is the vacuum wavelength in the same unit.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Scalar and batch functions are available at the crate root and through their function modules.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. Its two
//! dependencies are `libm` for elementary functions and `ricemath-core` for shared number and
//! measured-value types used by uncertainty calls. Transcendental math goes through `libm`, so
//! results are the same bits on every platform.
//!
//! ```
//! use ricemath_paraxial::{Ray, propagation, system_matrix, thin_lens, trace_ray};
//! // A ray parallel to the axis through a lens of focal length 0.1 meets the axis 0.1 after it.
//! let m = system_matrix(&[thin_lens(0.1_f64).unwrap(), propagation(0.1).unwrap()]).unwrap();
//! let out = trace_ray(m, Ray::new(0.002, 0.0)).unwrap();
//! assert!(out.height.abs() < 1e-18);
//! ```
//! Root exports cover every function module:
//!
//! ```
//! use ricemath_paraxial::{self as optics, Complex, Ray};
//! # fn main() -> Result<(), optics::Error> {
//! let lens = optics::thin_lens(0.1_f64)?;
//! assert!(optics::rayleigh_range(0.001, 1e-6, 1.0)? > 0.0);
//! assert!(optics::transform_q(lens, Complex::new(0.0, 1.0))?.im > 0.0);
//! assert!(optics::g_parameter(1.0_f64, 0.5)? > 0.0);
//! assert!(optics::thin_lens_image(0.1_f64, 0.2)?.distance > 0.0);
//! assert!(optics::cardinal_points(lens, 1.0, 1.0)?.power > 0.0);
//! let sums = optics::surface_seidel(
//!     0.0_f64, 1.0, 1.5, Ray::new(0.01, 0.02), Ray::new(0.02, 0.01),
//! )?;
//! assert!(sums.petzval.abs() <= f64::EPSILON);
//! # Ok(())
//! # }
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

mod dual;
mod error;
mod float;
mod number;
mod types;

pub mod batch;
pub mod beam;
mod beam_u;
pub mod cardinal;
mod cardinal_u;
pub mod cavity;
mod cavity_u;
pub mod gaussian;
mod gaussian_u;
mod gaussian_u2;
pub mod lens;
mod lens_u;
pub mod matrix;
mod matrix_group_u;
mod matrix_u;
pub mod modes;
mod q_group_u;
pub mod seidel;
mod seidel_u;
pub mod uncertain;
mod uncertain_many;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::{CardinalPoints, Complex, Image, Ray, RayMatrix, SeidelSums, Waist};

// Root-level re-exports of every function module.
pub use batch::{BatchError, batch_kernel, divergence_half_angle_batch, rayleigh_range_batch};
pub use beam::{transform_q, waist_after_system};
pub use cardinal::cardinal_points;
pub use cavity::{cavity_waist, g_parameter, gouy_phase_one_pass, mirror_spot_radii};
pub use gaussian::{
    beam_radius, divergence_half_angle, gouy_phase, rayleigh_range, waist_from_beam,
    wavefront_curvature,
};
pub use lens::{thick_lens_focal_length, thick_lens_matrix, thin_lens_image};
pub use matrix::{
    compose, curved_interface, curved_mirror, determinant, propagation, system_matrix, thin_lens,
    trace_ray,
};

pub use seidel::surface_seidel;

// Generated number forms, also available through their function modules.
pub use beam::{mode_matching_distances_ratio, waist_after_system_ratio};
pub use cardinal::{cardinal_points_ratio, matrix_from_cardinal_ratio, system_image_ratio};
pub use cavity::{
    cavity_waist_ratio, g_parameter_ratio, gouy_phase_one_pass_ratio, mirror_spot_radii_ratio,
};
pub use gaussian::{
    beam_radius_ratio, divergence_half_angle_m2_ratio, divergence_half_angle_ratio,
    gouy_phase_hermite_gauss_ratio, gouy_phase_laguerre_gauss_ratio, gouy_phase_ratio,
    rayleigh_range_m2_ratio, rayleigh_range_ratio, waist_from_beam_ratio,
    wavefront_curvature_ratio,
};
pub use lens::{
    abbe_number_ratio, achromat_powers_ratio, axial_colour_ratio, partial_dispersion_ratio,
    secondary_spectrum_ratio, thick_lens_focal_length_ratio, thick_lens_matrix_ratio,
    thin_lens_image_ratio,
};
pub use matrix::{
    curved_interface_ratio, curved_mirror_ratio, grin_medium_ratio, propagation_ratio,
    real_refract_ratio, real_transfer_ratio, thin_lens_ratio,
};
pub use modes::{
    elliptical_gauss_amplitude_ratio, hermite_gauss_amplitude_ratio, hermite_gauss_intensity_ratio,
    laguerre_gauss_amplitude_ratio, laguerre_gauss_intensity_ratio,
};
pub use seidel::{
    best_form_shape_ratio, stop_shift_seidel_ratio, surface_seidel_ratio, system_seidel_ratio,
    thin_lens_seidel_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
