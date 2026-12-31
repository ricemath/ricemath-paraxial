step "Assistant: catalog examples, search questions and checker self-test"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PARAXIAL_LIB="$PWD/target/release/libricemath_paraxial_capi.so" python3 tools/check_assistant.py pyrmathparaxial --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PARAXIAL_LIB="$PWD/target/release/libricemath_paraxial_capi.so" python3 tools/check_assistant.py pyrmathparaxial
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py
step "Assistant: installed wheel resource matches the documentation"
(cd target/wheel-run && env -u RICEMATH_PARAXIAL_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
    "$REPO/target/wheel-venv/bin/python" "$REPO/python/tests/test_assistant.py")
