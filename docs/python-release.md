# Releasing pyrmathparaxial to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and, on a `py-v*` tag, publishes
them to PyPI with trusted publishing. No token and no secret are stored in the repository.

## Release steps

1. Bump `version` in `python/pyproject.toml` (the tag must match it).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.0`.
4. The `wheels` jobs build the wheels; the `publish` job checks the version against the tag,
   checks the file names in `dist`, and uploads them to PyPI.

A tag `v*` (the Rust crate tag) does not start this workflow.

## Trusted publisher (set up once, before the first tag)

On PyPI, add a trusted publisher to the project `pyrmathparaxial` with these fields:

- PyPI project: `pyrmathparaxial`
- Owner: `ricemath`
- Repository: `ricemath-paraxial`
- Workflow: `wheels.yml`
- Environment: `pypi`
