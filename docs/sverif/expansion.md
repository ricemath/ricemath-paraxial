# Expansion plan after release 0.1 (SVERIF 3)

This document writes no code. It scopes functions to add after release 0.1 of `ricemath-paraxial` (shelf row
WAVE-5). A later row can start from it without more research.

## Inputs and limits

- Read: `AGENTS.md`, `PLAN.md` ("Scope of release 0.1", "Later, not in 0.1"), `PROVENANCE.md`, `spec/` (16 files),
  the `pub use` lines of `src/lib.rs`.
- SKIPPED: names and docstrings of the upstream module of rayoptics (BSD-3-Clause). `PROVENANCE.md` lists it as
  not read, so no network try was made. Sibling and adjacent topics below come from `PLAN.md` and textbook topics.
- Every source here is a textbook or a paper (cite, no text read: `read: none`, locator `missing`). No data table
  with its own terms is used. Glass catalogs need an owner check (candidate 16).
- Status of the "Later, not in 0.1" list on the base: `spec/` already holds implemented specs for M^2 beams and
  the Gouy phase of higher modes (`m2_beam`), chromatic aberration (`chromatic`), GRIN and matrix power
  (`grin_power`), real ray steps (`real_ray`), system Seidel sums and stop shift (`system_seidel`),
  thin-lens Seidel forms (`thin_lens_seidel`), round-trip analysis (`round_trip`), system image
  (`system_image`) and mode matching (`mode_matching`). These are not candidates.

## Size rule

One size is one row of size m. Core: a Rust function group with spec, oracle and fixtures is 1 row (2 for a
group of 4 or more functions or a new type). Each done-bar binding adds rows: C (`capi/`), wasm (`wasm/`),
Go pure (`go/`), Go cgo (`go/cgo/`), Python ctypes (`python/ricemath_paraxial/`) and pyo3. A group of
functions needs 1 row per binding, so a group costs core + 6 binding rows (pyo3 counted as one).
The sizes below are the core rows; add 6 for the bindings of a group. Oracle routes are as in `spec/`:
O (mpmath, 60 digits), X (numpy, float64), P (properties of the crate).

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `waist_from_divergence<T>(half_angle, wavelength, index) -> Result<T, Error>` | Data sheets give the divergence, not the waist (frequent use; Siegman, Lasers) | Textbook relation; book, cite | O, X, P | 1 (group G1) | none |
| 2 | Convenience | `waist_from_rayleigh_range<T>(rayleigh_range, wavelength, index) -> Result<T, Error>` | Inverse of `rayleigh_range`; a cavity gives zR first (Siegman, Lasers) | Textbook relation; book, cite | O, X, P | 1 (group G1) | none |
| 3 | Convenience | `distance_for_radius<T>(waist_radius, rayleigh_range, radius) -> Result<T, Error>` | Where does the beam reach a given radius (aperture or fibre size)? Inverse of `beam_radius` (Kogelnik and Li, paper) | Paper, cite | O, X, P | 1 (group G1) | none |
| 4 | Convenience | `radius_from_fwhm<T>(fwhm)` and `fwhm_from_radius<T>(radius)` | Cameras and profilers report FWHM; the crate uses the 1/e^2 radius (frequent use) | Textbook relation of a Gaussian; cite | O, X, P | 1 | none |
| 5 | Convenience | `lensmaker_power<T>(index, curvature1, curvature2)` and `lensmaker_second_curvature<T>(index, curvature1, power)` | Users have index and radii, not the power; and the inverse design step (Born and Wolf, lens relations) | Book, cite | O, X, P | 1 | none |
| 6 | Convenience | `trace_ray_path<T>(matrices: &[RayMatrix<T>], ray: Ray<T>, out: &mut [Ray<T>]) -> Result<(), Error>` | Batch form of `trace_ray`: the ray after every element, for plots (no allocation: caller owns `out`) | Own design; no source needed | P (against `trace_ray`) | 1 | none |
| 7 | Convenience | `lagrange_invariant<T>(marginal: Ray<T>, chief: Ray<T>, index) -> Result<T, Error>` | Check of a ray trace and the etendue of a system; the invariant is the same at every plane (Born and Wolf) | Book, cite | O, X, P | 1 | none |
| 8 | Sibling | `tilted_mirror_power_tangential<T>(curvature, incidence_angle)` and `..._sagittal` | Ring and folded cavities: a tilted mirror has two powers. PLAN.md reason "ring cavities later" is partly gone: `round_trip` exists; the tilt formulas are still missing | Textbook relation (Kogelnik and Li, paper); cite | O, X, P | 1 | none |
| 9 | Sibling | `astigmatic_beam_radii<T>(x: GaussianPlane<T>, y: GaussianPlane<T>, z) -> Result<[T; 2], Error>` | PLAN.md: "astigmatic and elliptical beams" later. Still holds: laser diodes are astigmatic | Siegman, Lasers; cite | O, X, P | 2 | New type `GaussianPlane` in `src/types.rs` (owner decision: a row may not edit it today) |
| 10 | Sibling | `hermite_gauss_amplitude<T>(order, x, radius) -> Result<T, Error>` | PLAN.md: "higher-order modes" later. Holds for the profile; the Gouy phase is done in `m2_beam` | Siegman, Lasers; cite | O, X, P | 2 | Hermite recurrence via a fixed loop, no allocation; research on accuracy at high order |
| 11 | Sibling | `real_trace_sequence<T>(surfaces: &[Surface<T>], ray, out: &mut [Ray<T>]) -> Result<(), Error>` | PLAN.md: "real (exact) ray tracing" later. `real_ray` has one step only; a sequence is the missing part | Welford, Aberrations of Optical Systems; cite | O, P | 2 | New type `Surface`; owner check on how far real tracing goes (lens design is out of scope) |
| 12 | Sibling | `Quantity` unit types | PLAN.md: "unit types" later. Reason is weaker now: C2 makes the crate unit-neutral and `no_std` | None | none | not sized | Owner decision first; probably a separate crate, not this one |
| 13 | Adjacent | `entrance_pupil_position<T>(system: RayMatrix<T>, stop_distance)` and `exit_pupil_position` | A user of `cardinal_points` and `seidel` needs pupils to get the chief ray. Owner: this crate (WAVE-5) | Born and Wolf; cite | O, X, P | 1 | none |
| 14 | Adjacent | `airy_radius<T>(wavelength, f_number)`, `f_number<T>(focal_length, aperture)`, `numerical_aperture<T>(index, half_angle)` | Diffraction limit next to the paraxial image. Owner: this crate for the three formulas, or a diffraction crate if the catalog gets one | Born and Wolf (book, cite); first zero of Bessel J1 needs a constant (no typed fixture: from mpmath in the generator) | O, X, P | 1 | Owner check: which catalog crate owns diffraction |
| 15 | Adjacent | `fresnel_reflectance<T>(index1, index2, angle)` | Surface loss after a ray trace. Owner: `ricemath-thinfilm` (WAVE-3) | Born and Wolf; cite | O, X, P | 1 | Another crate; not this one |
| 16 | Adjacent | `sellmeier_index<T>(coefficients: &[T; 6], wavelength)` | Index from a glass formula feeds every function here. Owner: `ricemath-materials-optical` (WAVE-6) | Formula: textbook. Catalog coefficients (any glass maker's table) have their own terms: **owner check** | O, X | 1 | Another crate; data licence check; this crate keeps glass data as caller input (PLAN.md) |

## Draft specs

Six drafts with `status: proposed` are in `docs/sverif/proposed/`. They are not in `spec/`, so
`tools/check_specs.py` does not read them.

- `gaussian_inverse.yaml`: candidates 1, 2, 3 (group G1).
- `beam_width_convert.yaml`: candidate 4.
- `lensmaker.yaml`: candidate 5.
- `trace_ray_path.yaml`: candidate 6.
- `lagrange_invariant.yaml`: candidate 7.
- `tilted_mirror.yaml`: candidate 8.

## Ranked list (best first)

1. `gaussian_inverse` (1, 2, 3): the most frequent inputs; 1 core row. Decide before work: that a distance
   result is the non-negative magnitude (the beam has two planes, at +z and -z), and the error for a radius
   below the waist (`NoValue` or `InvalidInput`).
2. `lensmaker` (5): 1 core row. Decide: the curvature sign rule of C2 for both surfaces, and whether
   `thin_lens` in `matrix` should get a power-based entry.
3. `beam_width_convert` (4): 1 core row. Decide: the constant `sqrt(2 ln 2)` is computed through `libm`,
   and whether D4-sigma and 10/90 widths are in scope.
4. `trace_ray_path` (6): 1 core row, no oracle needed beyond `trace_ray`. Decide: the error for an `out` slice of
   the wrong length (name `out`), and the C ABI form of a caller buffer.
5. `lagrange_invariant` (7): 1 core row. Decide: the sign rule for the pair (marginal, chief), and the
   use of the slope in the medium (C2), not the reduced slope.
6. `tilted_mirror` (8): 1 core row. Decide: one function with two results (needs a type) or two
   functions (as drafted), and the sign of the angle (only `cos` is used).

Not drafted, in order of value: 13 (pupils), 14 (diffraction formulas, owner check), 9 and 10 (new types:
owner must allow a type row first), 11 (scope of real tracing), 16 and 15 (other crates), 12 (owner decision).
