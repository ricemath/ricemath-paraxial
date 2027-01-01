step "WebAssembly number-form examples and coverage"
nice -n 10 cargo build --offline --locked $J --release -p ricemath-paraxial-wasm --target wasm32-unknown-unknown
node wasm/tests/number-forms.mjs target/wasm32-unknown-unknown/release/ricemath_paraxial_wasm.wasm
