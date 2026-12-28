#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, compile, tests and the examples of the page.
set -euo pipefail
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$(readlink -f "$0")")/.."

command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
_stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$_stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $_stdlib" >&2; exit 1; }

echo "Kotlin: generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-viewfactor-capi
_lib="$PWD/target/release/libricemath_viewfactor_capi.so"
[ -f "$_lib" ] || { echo "Kotlin: $_lib was not built" >&2; exit 1; }

rm -rf target/kotlin
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/test target/kotlin/examples
echo "Kotlin: compile the Java sources and the Kotlin package"
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/viewfactor/*.java
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/viewfactor/kotlin/*.kt
_cp="target/kotlin/classes:target/kotlin/java:$_stdlib"
_run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.viewfactor.lib="$_lib" "$@"
}

echo "Kotlin: compile and run the tests"
kotlinc -Werror -jvm-target 22 -cp "$_cp" -d target/kotlin/test kotlin/src/test/kotlin/TestMain.kt
for _t in coverage replay errors page; do
  _run -cp "$_cp:target/kotlin/test" TestMainKt "$_t"
done

echo "Kotlin: examples of the page"
python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("kotlin/README.md").read_text(encoding="utf-8")
pairs = re.findall(r"```kotlin\n(.*?)```\n\n```text\n(.*?)```", page, re.DOTALL)
if len(pairs) < 2:
    message = "the page needs at least 2 examples with their output"
    raise SystemExit(message)
for i, (code, out) in enumerate(pairs):
    folder = Path(f"target/kotlin/examples/e{i}")
    folder.mkdir(parents=True)
    (folder / "Example.kt").write_text(code, encoding="utf-8")
    (folder / "expected.txt").write_text(out, encoding="utf-8")
Path("target/kotlin/examples/count").write_text(str(len(pairs)), encoding="utf-8")
PY
_n=$(cat target/kotlin/examples/count)
for ((_i = 0; _i < _n; _i++)); do
  _d="target/kotlin/examples/e$_i"
  kotlinc -Werror -jvm-target 22 -cp "$_cp" -d "$_d/out" "$_d/Example.kt"
  _run -cp "$_cp:$_d/out" ExampleKt > "$_d/actual.txt"
  diff -u "$_d/expected.txt" "$_d/actual.txt"
done
echo "Kotlin: all checks passed"
