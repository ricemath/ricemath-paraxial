# Methods: batch

## batch_kernel

Reports the name of the engine that the batch functions use.

**Definition.** The result is the string `"scalar"` when the feature `simd` is off or the check
`simd::available()` is false. With `simd` on and the check true, it is `"neon"` on `aarch64` and
`"avx2"` otherwise. It calculates no physical quantity and has no input, no range and no error.
