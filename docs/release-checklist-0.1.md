# Release checklist 0.1.0 (owner steps)

Nothing is published. Version is 0.1.0 in `Cargo.toml`, `Cargo.lock` and `CITATION.cff`; `Cargo.toml` still
has `publish = false`. The owner runs the steps below in order.

## Owner steps

1. Licence check. Command: `cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md | head -60`. Expected: MIT and
   Apache-2.0 texts, copyright holder Kevin J. Rice, provenance rows that match `AGENTS.md` section 1.
2. Review the package file list. Command: `cargo package --list --allow-dirty --offline`. Expected: the
   sources, `README.md`, `CHANGELOG.md`, the licences, `tests/` and `tests/fixtures/` files; no `target/`.
3. Remove the guard. Edit `Cargo.toml`: delete the line `publish = false` and its comment. Expected:
   `git diff Cargo.toml` shows only those lines removed.
4. Dry run of the publish. Command: `cargo publish --dry-run`. Expected: the last lines are
   `Packaged N files` and `warning: aborting upload due to dry run` (this step needs the network).
5. Tag. Command: `git tag -a v0.1.0 -m "ricemath-paraxial 0.1.0"`. Expected: `git tag -l v0.1.0` prints `v0.1.0`.
6. Push and publish. Commands: `git push origin v0.1.0`, then `cargo publish`. Expected: `Published
   ricemath-paraxial v0.1.0`.

## Open decisions (PLAN.md)

- O1: the sign conventions of C2 (non-reduced slopes, curvature signs, unfolded mirrors, `Waist` position
  relative to the plane). Changing them after 0.1 breaks the API.
- O2: the confocal rule of `cavity` (the symmetric limit at exactly `g1 = g2 = 0`, `NoValue` on the other
  edges).
- O3: the sign rule of the Seidel sums was checked against an exact ray trace for `S_I` only; `S_II` to
  `S_V` were derived in the seed session and not compared with a book.

## Later, not in 0.1

Real (exact) ray tracing, higher-order modes, M^2 beams, astigmatic and elliptical beams, ring cavities,
system Seidel sums over a slice, thin-lens Seidel closed forms, chromatic aberration, glass dispersion,
unit types, the Python package, calculator pages, a C ABI and other languages, the platform matrix, a CI
workflow file (an owner step), a speed measurement, a 1.85 toolchain build for the MSRV.

## Commands run in this row

- `tools/gate.sh`: last line `GATE GREEN`.
- `cargo package --list --allow-dirty --offline`: NOT run in this row. The session tool policy asked for
  approval and none was given, so there is no output to record. The owner runs step 2.
  Static check instead: `Cargo.toml` has no `include` or `exclude` key, and `git ls-files tests/fixtures`
  lists `MANIFEST`, `values.tsv` and `values_f32.tsv`, the only files in that folder; none is git-ignored
  (`tests/common/mod.rs` reads `values.tsv` and `values_f32.tsv`). So cargo packages all of them.
  This is a reading of the rules, not a result of the command.
