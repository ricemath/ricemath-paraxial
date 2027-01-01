step "WebAssembly number-form examples and coverage"
nice -n 10 cargo build --offline --locked $J --release -p ricemath-paraxial-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
nice -n 10 cargo run --offline --locked $J --quiet -p ricemath-paraxial-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/number-forms.mjs target/wasm32-unknown-unknown/release/ricemath_paraxial_wasm.wasm
