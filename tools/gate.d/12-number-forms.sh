step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-viewfactor-wasm
node --test wasm/tests/number-forms.mjs wasm/tests/number-forms-generated.mjs
node wasm/tests/check-types.mjs target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm
