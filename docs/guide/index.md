# Choose a paraxial optics function

Choose Rust functions for ABCD ray tracing, Gaussian laser beams, resonator modes, lens images
and Seidel aberration sums, with lengths in one consistent unit and angles in radians.
Each guide gives a runnable example, input units and ranges, errors, and fixture validation bounds.

## What you can compute

These pages follow the task groups in the [README](../../README.md#what-you-can-compute).

- [Trace rays through ABCD matrices](trace-rays-through-abcd-matrices.md): Build ray transfer matrices and trace height and slope through optical elements.
- [Compute Gaussian beam radius and curvature](gaussian-beam-radius-and-curvature.md): Compute spot size, Rayleigh range, wavefront curvature, Gouy phase, divergence and the original waist.
- [Propagate a Gaussian beam through an optical system](gaussian-beam-through-optical-system.md): Apply the complex q law to obtain an output beam parameter or waist.
- [Compute two-mirror laser cavity modes](two-mirror-laser-cavity-modes.md): Compute stability parameters, mode waist, mirror spots and one-pass Gouy phase.
- [Compute lens images and cardinal points](lens-images-and-cardinal-points.md): Use the thick lensmaker relation, thin lens equation and system focal, principal and nodal points.
- [Compute Seidel surface aberration sums](seidel-surface-aberration-sums.md): Compute spherical aberration, coma, astigmatism, Petzval curvature and distortion for one surface.
- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give each input a standard deviation and get the result with its standard deviation. Plain calls do not change.

## Which function do I need?

| Question or synonym | Functions | Guide |
|---|---|---|
| How do I trace a ray through free space, a lens, a mirror or refraction? | `propagation`, `thin_lens`, `curved_mirror`, `curved_interface`, `trace_ray` | [ABCD ray transfer matrices](trace-rays-through-abcd-matrices.md) |
| How do I combine optical elements or check the matrix determinant? | `compose`, `system_matrix`, `determinant` | [ABCD matrix products](trace-rays-through-abcd-matrices.md) |
| What is the laser spot size, Rayleigh length, wavefront radius or Gouy phase? | `rayleigh_range`, `beam_radius`, `wavefront_curvature`, `gouy_phase` | [Gaussian beam radius and curvature](gaussian-beam-radius-and-curvature.md) |
| What is the far-field divergence half-angle, or the waist from a measured spot and curvature? | `divergence_half_angle`, `waist_from_beam` | [Gaussian divergence and waist recovery](gaussian-beam-radius-and-curvature.md) |
| Where is the focus of a Gaussian beam after a lens or an ABCD system? | `transform_q`, `waist_after_system` | [Complex q parameter and output waist](gaussian-beam-through-optical-system.md) |
| Is a two-mirror resonator stable, and what are its mode size and Gouy phase? | `g_parameter`, `cavity_waist`, `mirror_spot_radii`, `gouy_phase_one_pass` | [Laser cavity modes and g parameters](two-mirror-laser-cavity-modes.md) |
| What is the effective focal length or vertex matrix of a thick lens? | `thick_lens_matrix`, `thick_lens_focal_length` | [Thick lensmaker relation](lens-images-and-cardinal-points.md) |
| Where is the image and how large is it? Where are the principal planes and nodal points? | `thin_lens_image`, `cardinal_points` | [Gaussian lens equation and cardinal points](lens-images-and-cardinal-points.md) |
| How do I compute third-order aberrations, including coma and field curvature? | `surface_seidel` | [Seidel surface sums and Petzval curvature](seidel-surface-aberration-sums.md) |

`wavefront_curvature` returns inverse radius `1/R`; `g_parameter` alone does not test cavity
stability. See the linked guides for conventions and the errors that signal no finite result.
All README task groups have pages; no pages remain to write for those groups.
