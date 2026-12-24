Plan: fix the latest review findings (clippy unwrap_used in capi/tests/measured_double.rs, link test failure for missing exports).
Found: all 94 _u/_propagate exports exist in capi/src/uncertain_f64.rs and the header; link test already passes.
Done: measured_double.rs now returns Result (no unwrap/expect, core::error). Clippy on capi and fmt are clean.
