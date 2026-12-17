# PLAN: ricemath-paraxial

Status 2026-12-01: 0.1.0 ready for the owner's publish (all 49 functions, report and release checklist
written; nothing is published). The rows below are drafted for the SkyBuild
project of this repository; a row key is written here by its tail (the service adds the project prefix
`PARAXIAL-`). Nothing is published. Plan source: the owner's `ricemathplan` directory
(domains/wave-acoustics-optics.md row WAVE-5; 08-owner-decisions.md decision D13; 10-catalog-strategy.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate (plan row WAVE-5 has no overlap or risk note)

1. The plan survey found one small Rust crate for ray optics (`prakash`) and the Python package
   rayoptics (BSD-3-Clause); neither gives `no_std` Gaussian beam and cavity relations with stated error
   bounds.
2. `no_std`, `f32` and no allocation put beam and cavity relations on laser controllers and
   microcontrollers, where the Python packages cannot run.
3. Each function has generated fixtures (mpmath at 60 digits, two independent routes, one of them an
   exact ray trace for the Seidel sums) and stable forms where the textbook forms cancel or overflow
   (nearly flat cavity mirrors, a far beam, a large q, a marginal ray through the centre of curvature).
4. Pure physics, no design code (owner decision D13 does not apply); no data table in 0.1: glass
   indices and catalogs are caller inputs. Provenance per function.
5. It is the base of later language bindings and calculator pages, and of the sibling crates
   `ricemath-thinfilm` (WAVE-3) and `ricemath-materials-optical` (WAVE-6), with no dependency between
   them.

## Scope of release 0.1

Paraxial optics for `f32` and `f64` (49 functions):

- `matrix` (seed): the ABCD matrices of free propagation, a thin lens, a curved mirror (unfolded) and a
  curved or flat refracting surface; the product of two matrices and of a slice; the trace of a ray;
  the determinant.
- `gaussian`: the Rayleigh range, beam radius, wavefront curvature, Gouy phase, far-field half-angle of a
  Gaussian beam, and the waist from the beam radius and curvature at a plane.
- `beam`: the q law `q' = (A q + B) / (C q + D)` and the waist after a system.
- `cavity`: the g parameter, the waist and its position, the mirror spot radii and the Gouy phase of
  one pass of a two-mirror resonator.
- `lens`: the vertex matrix and the focal length of a thick lens, the image of a thin lens.
- `cardinal`: the power and the focal, principal and nodal points of a system matrix.
- `seidel`: the five Seidel sums of one spherical refracting surface from the paraxial marginal and
  chief rays.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate; dependency `libm` only, no dev-dependency; lint
standard v1 from the first commit.

Adjustments to the plan row WAVE-5 (2026-12-01):

1. "Thin/thick lens systems": single thick lenses and any system as a product of matrices; the cardinal
   points of any matrix. No lens design, no optimization, no glass catalog in 0.1.
2. "Seidel aberration coefficients": the sums of one surface; the sums of a system are the sums of its
   surfaces with the rays of `trace_ray` (a caller loop). A system function over a slice of surfaces,
   thin-lens closed forms (shape and position factors) and the stop-shift functions are later.
3. "Cavity stability": the two-mirror resonator with the stability rule `0 < g1 g2 < 1` (strict) and the
   symmetric confocal cavity `g1 = g2 = 0` as the limit along `g1 = g2`. Ring cavities and general
   round-trip analysis of a caller matrix are later (the caller can use `transform_q`).
4. The Rust crate `prakash` and the Python package rayoptics were not read (no code port; nothing was
   downloaded).

Later, not in 0.1: real (exact) ray tracing, higher-order modes (Hermite-Gauss, Laguerre-Gauss), M^2
beams, astigmatic and elliptical beams, ring cavities, system Seidel sums over a slice, thin-lens Seidel
closed forms, chromatic aberration, glass dispersion (crate `ricemath-materials-optical`), unit types,
the Python package (its own repository), calculator pages, other languages, the platform
matrix of the owner decision of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `NAN`, `INFINITY`, `NEG_INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations (`abs`, `min`, `max`, `sqrt`, `atan2`, `hypot`, `from_f64`, `to_f64`, `is_nan`, `is_finite`). `sqrt`, `atan2`, `hypot` go through `libm`. |
| C2 | Conventions: light travels in the direction of increasing `z`; a ray is `(height, slope)` with the slope in the medium (not the reduced slope `n u`), so a matrix from index `n1` to `n2` has the determinant `n1 / n2` and the q law holds unchanged across a change of index; a curvature is `1 / R` (0 for flat), positive when the centre of curvature lies after a refracting surface, positive for a concave mirror; mirrors are unfolded. Lengths are in any one unit of the caller; wavelengths are vacuum wavelengths in that unit; angles in radians. The crate is unit-neutral. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments; the name is the name of the argument (a structured argument is one name). Helpers: `crate::error::{invalid, no_value, check_finite, check_positive, check_non_zero, check_matrix, check_ray, value, fields, matrix_value}`. A structured result with one field that is not finite is `NoValue`. |
| C4 | The functions are free functions with names that are unique in the crate, so the crate root can re-export all of them. |
| C5 | Shared types in `src/types.rs`: `RayMatrix { a, b, c, d }`, `Ray { height, slope }`, `Complex { re, im }`, `Waist { radius, position }` (position: the waist relative to the reference plane, negative when the waist lies before it), `Image { distance, magnification }`, `CardinalPoints` (power and six points), `SeidelSums` (five sums). Data only. |
| C6 | No allocation: values and slices in, values out. |
| C7 | Stable forms, each stated in the stub doc: `hypot` for `sqrt(1 + x^2)` and for `z^2 + zR^2` (Gaussian beam); Smith's division for the q law; `1 - g1 g2 = u1 + u2 - u1 u2` with `u = L c` and `atan2` for the Gouy phase (cavity); a branch of the lens equation by `|s|` against `|f|`; `S_V` without the division by `A` (Seidel); `sqrt(a) * sqrt(b)` where `a b` underflows `f32`. |
| C8 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale` is `|o| + sum of |a do/da|` over the numeric arguments (for the complex result of `transform_q`: `|z| + sum |a| |dz/da|`, the same for both parts). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16, per function (all 49 functions have `k = 16`). The textbook forms fail the bounds in the hard cases (`tests/replay_guard.rs`). |
| C9 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 49 functions, columns `function variant args error o o_dec scale k x`; `args` holds the numeric arguments in the order of the signature (`;` between them; a matrix `a;b;c;d`, a ray `height;slope`, a complex number `re;im`, a waist `radius;position`, a slice of matrices spread out); the variant names the field of a structured result, `-` for a scalar result or an error row. |
| C10 | One public module per row (`gaussian`, `beam`, `cavity`, `lens`, `cardinal`, `seidel`), declared in the seed. A stub holds only its doc (row, signatures, spec name, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` has one test that names every helper. |
| C11 | Paraxial (first-order) optics, with the Seidel sums as third-order terms: the README says where the paraxial relations stop being valid (large angles, a far-field angle that is not small). |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the relations of paraxial optics (`PROVENANCE.md`). Each spec cites the book or paper with `read: none`
and no locator. No code of another optics library was read or copied. There is no independent paraxial
optics package in the oracle environment (rayoptics is not installed): route X is numpy only.

| Route | What | Where |
|---|---|---|
| O | The closed form of each relation in mpmath at 60 digits | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: the trace of the unit rays and mpmath matrix products, complex arithmetic of `q`, the self-consistent `q` of the round-trip matrix of a cavity (150 digits; the confocal cavity as the limit at `g = 1e-40`), Newton's lens equation, and for `S_I` the cubic term of an exact (real) ray trace through the sphere at 150 digits (the transverse aberration is `S_I / (2 n' u')`), with the stop-shift relations for `S_II`, `S_III`, `S_V`. The generator stops when O and S differ by more than 1e-35 relative (largest difference: about 3e-37) | the generator only |
| X | numpy float64 of the textbook form: a coarse check (an `x` farther than 1e-6 max(scale, 1) from `o` is dropped: 34 rows of the f64 file, the hard cases where the textbook form cancels, overflows or divides by 0) | the `x` column |
| P | Properties, defined in each spec: determinants multiply; a lens and its focal length focus a parallel ray; `w(zR) = sqrt(2) w0`; the q law of a product is two q laws; the symmetric cavity has its waist at `L / 2`; the image of the image is the object; a thin lens has `H = H' = 0`; the stop-shift relations of the Seidel sums | `tests/common/`, the test files |

Hard cases in the fixtures: a beam at `z / zR = 1e20` (`(z / zR)^2` overflows `f32`); a wavefront at
`z = 1e25` and at `z = zR = 1e-25`; `q = 1e20 + 1e20 i` through a lens (the textbook division overflows
`f32`); cavity mirrors of curvature `1e-9` and `1e-12` (`1 - g1 g2` cancels in both types); the confocal
cavity (`g1 = g2 = 0`); a thin lens with `f = 1e10`, `s = 1e30` (`s f` overflows `f32`); a beam with
curvature `1e33` at radius `1e-20` (and `1e293` at `1e-150` in `f64`); a marginal ray through the centre
of curvature (`A = 0`); a 20-element lens chain and a 10-period lens guide; an afocal system.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from a float mirror of the stated method, not from the code of the row. If a row cannot
meet a tolerance with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (variant, arguments), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `matrix`, oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| GAUSSIAN-BEAM | `gaussian`: 6 functions | - | done |
| Q-PARAMETER-LAW | `beam`: 2 functions | - | done |
| TWO-MIRROR-CAVITY | `cavity`: 4 functions | - | done |
| THICK-AND-THIN-LENS | `lens`: 3 functions | - | done |
| CARDINAL-POINTS | `cardinal`: 1 function | - | done |
| SEIDEL-SURFACE-SUMS | `seidel`: 1 function | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 49 functions in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN | done |
| WASM-1 to -5 | WebAssembly module `wasm/`, private JavaScript wrapper, types check, fixture replay with native bits, Node example and docs/wasm.md | C-LIBRARY-1 to -7 | done |
| PYTHON-1 to -4 | Python ctypes source package, API, fixture replay with native bits, thread test, example and docs/python.md (not published, no wheel) | C-LIBRARY-1 to -7 | done |
| R-PACKAGE | R package `r/` (`ricemath.paraxial`): `.Call` wrappers, testthat replay, user page | C-LIBRARY-1 to -7 | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
six rows without a dependency run in parallel and touch disjoint files.

## Open decisions for the owner

- O1: the sign conventions of C2 (non-reduced slopes, curvature signs, unfolded mirrors, `Waist`
  position relative to the plane). They are common in laser optics; lens design programs often use
  reduced slopes. Changing them after 0.1 breaks the API.
- O2: the confocal rule of `cavity` (the symmetric limit at exactly `g1 = g2 = 0`, `NoValue` on the
  other edges).
- O3: the sign rule of the Seidel sums was checked against an exact ray trace for `S_I` only; `S_II`
  to `S_V` follow from it by the stop-shift relations and the Petzval and distortion forms, which were
  derived in the seed session and not compared with a book.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that the textbook forms fail (`tests/replay_guard.rs`).
  The float mirror uses the C library of the host, the crate uses `libm`; the factor 4 covers the
  difference.
- No comparison with worked examples of a book (not read, nothing downloaded).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
