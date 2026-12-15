Plan: add src/simd/aarch64.rs (NEON, vmulq/vdivq, no fma), wire it in src/simd/mod.rs and batch_kernel, extend tests/batch.rs, add gate steps (clippy + qemu test for aarch64) and require_tool/require_target entries.
NEON kernels, gate steps, tests done and passing under qemu; task DoD line about SKIPPED conflicts with rule R9, followed R9 (missing tool fails gate). Full gate not run.
