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

## crates.io package

`Cargo.toml` has an `include` list, and the gate step `crates.io package: file list and size` checks the
file list of `cargo package --list --allow-dirty --offline` and the size of its gzip archive.

- Output line of the gate step: `crates.io package: 68 files, archive 313464 bytes`.
- Extra paths (the tuple `EXTRA` of the gate step): none. No test of the crate's functions reads a
  file outside the `include` list of step 1.
- Left-out files (the `"!/tests/<file>.rs"` entries at the end of `include`, owner answer 2026-12-07).
  Each checks the repository, not the crate, and does not build or pass in the packed copy:
  - `tests/doc_examples.rs`: reads `docs/guide/` pages and `docs/metadata.toml`, checks the README and
    guide link targets in the repository, and reads the `Cargo.toml` that `cargo package` writes again.
  - `tests/fn_docs.rs`: runs `tools/lint/check_fn_docs.py`.
  - `tests/gate.rs`: reads `tools/gate.sh`.
- Trusted publishing, after the first publish by hand (owner steps):
  1. crates.io: crate `ricemath-paraxial`, Settings, Trusted Publishing, add a GitHub publisher:
     repository `ricemath/ricemath-paraxial-rust`, workflow `release.yml`, environment `crates-io`.
  2. GitHub: repository Settings, Environments, add the environment `crates-io` with required reviewers.
  3. Later versions: set the version in `Cargo.toml`, `Cargo.lock` and `CITATION.cff`, then push the tag
     `v<version>`. A tag `v*` starts a light check in `.github/workflows/release.yml`, which checks that
     the tag matches the version. Trusted publishing sends the crate, and only when that version is not on crates.io.
- Proof run in this row (not a gate step):
  - `cargo package --allow-dirty --offline`: exit 0, last line
    ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.20s``.
  - `cargo test --offline` in a copy of `package/ricemath-paraxial-0.1.0/` of the cargo target folder,
    in a temporary folder outside the repository (removed after the run): exit 0, all test results
    `ok`, last line `all doctests ran in 0.69s; merged doctests compilation took 0.64s`.
