Starting by reading the requested project guidance and the pinned base text around dependency claims.
I will identify current Rust crate statements separately from historical and language-package statements.
Then I will update the source text only, preserve Cargo.toml and unrelated claims, and run focused checks.
The base search found the sole current-crate “only dependency” sentence in README; the crate-root doc omitted the shared crate.
I updated those two statements to name `libm` and `ricemath-core`, with core described by its shared numeric and measured types.
Historical CHANGELOG and other-language claims were not touched; next I will inspect the diff and run focused documentation checks.
