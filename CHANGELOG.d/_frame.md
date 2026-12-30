# Changelog

Release notes for users of `ricemath-paraxial`.

## Unreleased
<!-- parts -->
- The GitHub check runs with corrected tool versions in the shared gate image.
- GitHub gate setup fetches the published `ricemath-core` version declared by the root package before offline package tests.
- Fortran: the README has a complete example program with its output and the compile command. `fortran/test/check_readme_example.sh` (run by `fortran/check.sh`) compiles it, runs it and compares the output. No result changes.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation; the Languages line links to them. No result changes.
- C archives: the shared library names itself (SONAME `lib<name>.so` on Linux, install name `@rpath/lib<name>.dylib` on macOS), so a program that is linked with it finds it where it is installed, not in the build folder of the release machine. No result changes.
- Licences: `NOTICE` has the licence text of each crate that a compiled package contains (`tools/third_party_notices.py`, checked by the gate); the wheel, the npm package and the C archive carry `NOTICE` with the licence files, and `go/NOTICE` is a copy of the root file (`go/notice_copy_test.go`). The `libm` licence is MIT only. No result changes.
- Package tests: `tests/bibliography/**` (which runs `tools/bibliography.py`) is left out of the crate, so `cargo test` in the unpacked crate needs no python3; the checkout still runs it. The gate and the platform runs (`release-ci.yml`) test the crate package as a user gets it; `include` in `Cargo.toml` leaves out the tests of the repository itself (documents, lint, other languages), so `cargo test` in the unpacked crate is green. No result changes.
- Ada: the `gnatcheck` step of the gate uses `$HOME/.local/opt/gnatcheck/gate-bin` when it exists, fails on each non-zero exit code (it prints the findings or the tool messages), and `ada/gnatcheck.rules` has the four rules `Goto_Statements`, `Abort_Statements`, `Recursive_Subprograms` and `Metrics_Cyclomatic_Complexity:20`; the codebase has no finding. No result changes.

- Bit-identical transcendental results: `gouy_phase_hermite_gauss_u` and `gouy_phase_laguerre_gauss_u` took the standard library's `hypot` on `f64` for the standard deviation of the Gouy phase; they now call `libm::hypot`, and so do the other concrete `f64` calls of the inexact float methods. The gate runs `tools/check_std_float.py`, which fails on any method-call form of such a function in `src/`. No result changes beyond the last bits.
- Rust API change (for release 0.2.0; the package version does not change): `ricemath_paraxial::uncertain::{Measured, Uncertain, Warning, WarningKind, Unavailable, Field}` are now the shared types of `ricemath-core` (module `measured`), re-exported at the same paths, so a measured value of one ricemath library goes into another. `Fraction` is also exported, for `Measured::from_fraction`. `Measured::new` now returns the shared error `ricemath_core::measured::UncertainError`; the error of this library has a `From` for it, with the same texts. `WarningKind` has one more variant (`OutsideCalibration`). Results, warnings, error texts and the C, wasm and Python interfaces do not change.
- Continuous integration: the `gate` workflow runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests, not for each `task/...` branch push; a new push cancels an older run of the same ref except for tags and release branches.
- Sources: a register in `docs/bibliography/` and method pages in `docs/methods/` show the source and the method of the public functions of the modules batch, beam, cardinal, cavity, gaussian, lens, matrix, modes, seidel and types; `tools/bibliography.py --check` runs in the gate. Gaps stay listed in `docs/missing-citations.txt`. No result changes.
- MATLAB and Octave: add `achromat_powers`, `divergence_half_angle_m2`, `gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `matrix_from_cardinal`, `matrix_power`, `mode_matching_distances`, `mode_overlap`, `rayleigh_range_m2`, `round_trip_gouy`, `round_trip_q`, `round_trip_stability`, `system_image` and `system_seidel`; the test of the folder fails when a C function has no wrapper.
- Perl: add `rayleigh_range_m2`, `divergence_half_angle_m2`, `gouy_phase_hermite_gauss` and `gouy_phase_laguerre_gauss` with their `_f32` twins; each accepts measured inputs and keeps the mode orders exact.
- Tests: `cargo test` passes with only Rust installed; a test that needs `cc`, `c++`, `python3` or `bash` prints `SKIP:` when the program is missing, and fails when `RICEMATH_REPO_TESTS=1` (the gate sets it).
- Go, Ada, WebAssembly and JavaScript, and the Excel add-in: add the five mode functions (`hermite_gauss_amplitude`, `hermite_gauss_intensity`, `laguerre_gauss_amplitude`, `laguerre_gauss_intensity` and `elliptical_gauss_amplitude`), with replay tests against `tests/data/modes.tsv` and checked examples on each language page.
- MATLAB and Octave, R, Fortran, COBOL and the Excel add-in: add the five mode functions (`hermite_gauss_amplitude`, `hermite_gauss_intensity`, `laguerre_gauss_amplitude`, `laguerre_gauss_intensity` and `elliptical_gauss_amplitude`). An amplitude gives the real and the imaginary part. Each language has a test that replays rows of `tests/data/modes.tsv`, and its user page lists the functions.
- Ada: `tools/ada_uncertain_coverage.py` runs in the gate on the full list and fails when a C function with a `_u` or `_propagate` form has no Ada form (the `--half` option is gone); `docs/ada.md` names all 47 functions with an uncertainty form and has a plain example and an example with an uncertainty, both compiled and run by a test.
- Fortran: add the module `ricemath_paraxial_uncertain_forms` with a form with an uncertainty for the 43 other functions that have a `_propagate` form (generated by `fortran/gen/gen_uncertain.py`), the replay test `check_uncertain_forms` and the coverage test `tests/fortran_uncertain_coverage.rs`.
- COBOL: add `tools/cobol_uncertain_coverage.py`, run by the gate: it fails when a C function with a `_u` or `_propagate` form has no -U entry in `cobol/`.
- Go uncertainty coverage: `tools/go_uncertain_coverage.py` runs in the gate and fails when a C function with a `_u` or `_propagate` form has no exported `U` and `Propagate` form in `go/` and no reason in its list (empty today).
- C#: add an overload with the same name for each of the 47 functions with uncertain inputs. Each real input is a `Measured` (value and standard deviation, `Measured.Exact(x)` for an exact input), in the order of the plain method, and the result is a `Propagated` with the gradient and the `Warnings`. The `Propagate` methods of `ParaxialUncertain` take spans and a correlation matrix. New error kinds `InvalidStdDev` and `UnavailableOutput`. Plain calls do not change. The generator is `tools/csharp/gen_uncertain.py`.
- Go: add the `U` and `Propagate` forms of `SurfaceSeidel`, `StopShiftSeidel` and `ThinLensSeidel` (part 2, last functions); every function of the C header with an uncertain form now has both forms in `go/`, except `SystemSeidel` (slice inputs, out of scope in `docs/uncertainty-scope.md`).
- Go: add the `U` and `Propagate` forms of `SystemImage`, `CardinalPoints` and `MatrixFromCardinal` (part 2, continued). Still missing, to finish in a next task: `ModeOverlap`, `RealRefract`, `RoundTripGouy`, `RoundTripQ`, `RoundTripStability`, `StopShiftSeidel`, `SurfaceSeidel`, `ThinLensSeidel`, `TransformQ`, `WaistAfterSystem`.
- COBOL: add the `-U` entries for the second half (23) of the functions with an uncertain form (all 47 now have one), with call inputs and tests in `cobol/tests/uncertain.cob`.
- Go: add the `U` and `Propagate` forms of `AbbeNumber`, `AchromatPowers`, `AxialColour`, `BestFormShape`, `CavityWaist`, `CurvedInterface`, `CurvedMirror`, `GParameter`, `GouyPhaseOnePass`, `GrinMedium`, `Compose`, `Determinant`, `MirrorSpotRadii`, `ModeMatchingDistances` and `PartialDispersion`. Not yet: `CardinalPoints`, `MatrixFromCardinal`, `MatrixPower`, `ModeOverlap`.
- COBOL: add the `-U` entries for the first half (24) of the functions with an uncertain form: a copybook `RMPU<NAME>` and a call of the C `_propagate` function for each, tests against `tests/data/uncertain_reference.tsv`, and the list of the other 24 functions in `docs/uncertainty-scope.md`. Plain calls do not change.
- Ada: add `tools/ada_uncertain_coverage.py` (lists the C functions that have a `_u` or `_propagate` form and the ones that `ada/` does not have; `--half first|second`), and add uncertain overloads (`Measured` inputs, value, standard deviation, gradient and note) of `Beam_Radius`, `Gouy_Phase`, `Gouy_Phase_Hermite_Gauss`, `Gouy_Phase_Laguerre_Gauss`, `Divergence_Half_Angle` and `Divergence_Half_Angle_M2` in `Ricemath_Paraxial.Gaussian`. 14 functions of the first half are not written yet.
- Python: `wheels.yml` builds a source package (no built C library inside) and wheels for free-threaded Python 3.14t as `extra-` artifacts; the pyo3 crate has the features `abi3` (default) and `free-threaded`.
- Add the module `modes`: `hermite_gauss_amplitude`, `hermite_gauss_intensity`, `laguerre_gauss_amplitude`, `laguerre_gauss_intensity` and `elliptical_gauss_amplitude` (complex field and intensity of laser modes, total power 1; Rust only for now).
- C library and WebAssembly module: export the five mode functions as `rm_paraxial_hermite_gauss_amplitude`, `rm_paraxial_hermite_gauss_intensity`, `rm_paraxial_laguerre_gauss_amplitude`, `rm_paraxial_laguerre_gauss_intensity` and `rm_paraxial_elliptical_gauss_amplitude`, each in f64 and `_f32` form. An amplitude returns `re` and `im` in an `RmParaxialComplex`. The WebAssembly function numbers are 49 to 53. The language folders do not bind them yet.
- Excel add-in: add the 14 worksheet functions `ACHROMAT_POWERS`, `DIVERGENCE_HALF_ANGLE_M2`, `GOUY_PHASE_HERMITE_GAUSS`, `GOUY_PHASE_LAGUERRE_GAUSS`, `MATRIX_FROM_CARDINAL`, `MATRIX_POWER`, `MODE_MATCHING_DISTANCES`, `MODE_OVERLAP`, `RAYLEIGH_RANGE_M2`, `ROUND_TRIP_GOUY`, `ROUND_TRIP_Q`, `ROUND_TRIP_STABILITY`, `SYSTEM_IMAGE` and `SYSTEM_SEIDEL`, each with an example in `docs/excel-xll.md`, checked against the C library. `SYSTEM_SEIDEL` has no `_U` twin (the C library has no uncertain form for it).
- COBOL: add copybooks for the C header, tests that replay the stored test values through all 49 functions and check each kind of error, an example with its stored output, and the user page `cobol/README.md`; `tools/gate.sh` runs `cobol/check.sh` and fails when `cobc` is missing.
- C archives: add an archive for Windows on ARM64 (`aarch64-pc-windows-msvc`) and archives for x86-64-v3 and x86-64-v4 on Linux and Windows (built with `-fma` off and replayed against the baseline results); the normal archives do not change.
- Ada: add the package `Ricemath_Paraxial.Cavity` with `G_Parameter`, `Cavity_Waist`, `Mirror_Spot_Radii`, `Gouy_Phase_One_Pass`, `Round_Trip_Stability`, `Round_Trip_Q` and `Round_Trip_Gouy`, tested against the reference files. They have no uncertain forms yet.
- Excel add-in: add a `_U` twin for each of the 47 functions that accept uncertain inputs (the arguments are the inputs, then one standard deviation for each input; the result is a row value, std_dev, note for each output). Existing formulas do not change. The XLL does not have the `_U` functions yet.
- MATLAB and Octave: every bound function accepts scalar structs with `value` and `std_dev`, mixed with plain numbers, through the same names. The result holds `value`, `std_dev` and `gradient`; a near limit gives the warning `ricemath:paraxial:near_limit`. Plain calls do not change.
- Tests: add the final check `tests/uncertain_languages_final.rs` for the uncertain calls in Ada and Fortran; COBOL is recorded as not in scope (no COBOL library yet).
- Java: add the section "Numbers with an uncertainty" to `java/README.md`, with the plain call and the call with `Measured` side by side and an example that is compiled and run by the tests, and add the Java overloads to the functions page. Plain calls do not change.
- Fortran: add the module `ricemath_paraxial_uncertain` with the type `measured`, the result type `measured_result` (value, std_dev, gradient, note), the function `note_text` and an optional correlation matrix `corr`. `rayleigh_range`, `beam_radius`, `wavefront_curvature` and `gouy_phase` accept `measured` values under the same generic name. Plain calls do not change. Regenerate `ricemath_paraxial.f90` with `fortran/gen/gen_fortran.py`; `fortran/check.sh` now runs the `check_uncertain` program.
- Java: add an overload with the same name for each of the 47 functions with uncertain inputs. Each input is a `Measured`, in the order of the plain method (a record argument gives one `Measured` for each field), and the result is a `Propagated`. Plain calls do not change.
- R: every function accepts uncertain S3 objects (with `nominal` and `std_dev` methods) through the `_propagate` entry points; add the generics `nominal`, `std_dev`, `correlation` and `covariance`, the `near_limit` warning and the `unavailable` attribute. Plain calls do not change.
- Ada: add uncertain-number overloads with the same names for `Propagation`, `Thin_Lens`, `Curved_Mirror`, `Curved_Interface`, `Compose` and `Determinant` of `Ricemath_Paraxial.Matrix` (type `Measured`, optional correlation matrix, `Note` with `Image`). Plain calls do not change. The other Ada functions follow in a later change.
- Python (ctypes layer): every function accepts measured inputs through the `_propagate` entry points; add `NearLimitWarning` and the plain-first overloads of the type stub.
- Java: add the records `Measured` and `Propagated`, the class `ParaxialUncertain` with a `Propagate` method for each of the 47 functions with uncertain inputs, and the error kinds `INVALID_STD_DEV`, `NO_OUTPUT` and `UNAVAILABLE_OUTPUT`. Plain methods do not change.
- Add the `_u` and `_propagate` forms of `compose`, `determinant`, `matrix_power`, `trace_ray`, `transform_q`, `mode_overlap`, `round_trip_q`, `round_trip_gouy` and `round_trip_stability`. Each real number in a matrix or a complex beam parameter is one measured input.
- Add the NuGet package `RiceMath.Paraxial` with the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64, and the script `csharp/pack.sh` and workflow `nuget.yml` that build and test it. The workflow publishes nothing: the artifact `nuget-package` is uploaded by ricemath/ricemath-publish.

## 0.1.2 (2026-12-14)

- Add double-precision C calls `rm_paraxial_<name>_u` (measured inputs) and `rm_paraxial_<name>_propagate` (linked inputs, optional gradient) in `ricemath_paraxial_uncertain.h` for the 38 functions that have a Rust `_u` form. Plain calls do not change.

- Add optional AVX2 batch kernels with runtime detection under feature `simd`.
- Add optional ARM64 NEON batch kernels under feature `simd`. The gate lints and tests them with the emulator.
  Results keep scalar bits. Builds without `std` use scalar kernels.

- Add Rust batch APIs for Rayleigh range and divergence half-angle.
- Check slice lengths before writes and retain each scalar lane result.
- Report the current batch kernel as `scalar`, `avx2` or `neon`.

- Plain-language pages for the library and for each function.
- A list of the languages that are under construction.
- Rust: new batch functions `rayleigh_range_batch` and `divergence_half_angle_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
- Python: the package `pyrmathparaxial` 0.1.2 has the new pages.
- No change to the other functions or their results.

## 0.1.1 (2026-12-12)

What is new for a user:

- Rust: the README now explains the library for a new user, with a checked example.
- Python: the package `pyrmathparaxial` is on PyPI (version 0.1.1, 2026-12-10). It calls the same functions through ctypes.
- JavaScript and TypeScript: the package `@ricemath/paraxial` is on npm (version 0.1.1, 2026-12-12). It runs the library as WebAssembly.
- C library (static and shared, and a `no_std` static library), with a header that lists every function in `f64` and `f32`.
- Go, Perl, MATLAB and Octave, and Excel: build from a checkout of this repository, as the page of each language says. They are not in a package registry.

## 0.1.0 (2026-12-08)

First release on crates.io. It has 25 functions in `f32` and `f64`:

- Ray matrices: `propagation`, `thin_lens`, `curved_mirror`, `curved_interface`, `compose`, `system_matrix`,
  `trace_ray`, `determinant`.
- Gaussian beams: `rayleigh_range`, `beam_radius`, `wavefront_curvature`, `gouy_phase`,
  `divergence_half_angle`, `waist_from_beam`.
- Beams through systems: `transform_q`, `waist_after_system`.
- Cavities: `g_parameter`, `cavity_waist`, `mirror_spot_radii`, `gouy_phase_one_pass`.
- Lenses: `thick_lens_matrix`, `thick_lens_focal_length`, `thin_lens_image`.
- Cardinal points: `cardinal_points`.
- Seidel aberrations: `surface_seidel`.
- Every function returns a value or a clear `Error`. The crate works without `std` and allocates nothing.
