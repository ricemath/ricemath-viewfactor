step "assistant: function coverage, examples, search and package resource"
export PYTHONPATH=python
export PYTHONDONTWRITEBYTECODE=1
export RICEMATH_VIEWFACTOR_LIB="$PWD/target/release/libricemath_viewfactor_capi.so"
python3 tools/check_assistant.py pyrmathviewfactor --self-test
python3 tools/check_assistant.py pyrmathviewfactor
rustc --edition=2024 --test tests/assistant/catalog.rs -o target/assistant-tests
timeout 60 target/assistant-tests
# Check the installed wheel too, without source-tree imports.
if [ -x target/wheel-venv/bin/python ]; then
    timeout 60 target/wheel-venv/bin/python -I tests/assistant/test_assistant.py
fi
