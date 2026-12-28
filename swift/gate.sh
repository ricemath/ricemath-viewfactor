#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests and the example of the page.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$(readlink -f "$0")")/.."

echo "Swift: generated files are current"
python3 -I tools/gen_swift.py --check

echo "Swift: build the C library"
cargo build --release --offline --locked -p ricemath-viewfactor-capi
_lib="$PWD/target/release/libricemath_viewfactor_capi.so"
[ -f "$_lib" ] || { echo "Swift: $_lib was not built" >&2; exit 1; }

# The replay data are the files tests/fixtures/values.tsv and values_f32.tsv of the repository,
# the same files that the Java replay reads; no earlier step writes them.
for _f in tests/fixtures/values.tsv tests/fixtures/values_f32.tsv; do
  [ -s "$_f" ] || { echo "Swift: replay data $_f is missing" >&2; exit 1; }
done

mkdir -p target/swift
_flags=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")

echo "Swift: build and test"
swift test "${_flags[@]}" 2>&1 | tee target/swift/test.log
_runs=$(grep -E 'Executed [0-9]+ tests?, with' target/swift/test.log | tail -n 1 | sed -E 's/.*Executed ([0-9]+) tests?, with ([0-9]+) failures.*/\1 \2/')
[ -n "$_runs" ] || { echo "Swift: no XCTest summary line in the output" >&2; exit 1; }
_n=${_runs% *}
_bad=${_runs#* }
[ "$_n" -ge 1 ] || { echo "Swift: no test was executed" >&2; exit 1; }
[ "$_bad" -eq 0 ] || { echo "Swift: $_bad test failures" >&2; exit 1; }
if grep -Eiq 'skipped|XCTSkip' target/swift/test.log; then
  echo "Swift: a test was skipped" >&2
  exit 1
fi
if grep -Eq 'warning:' target/swift/test.log; then
  echo "Swift: the build gave a warning" >&2
  exit 1
fi
echo "Swift: $_n tests executed"

echo "Swift: example of the page"
rm -rf target/swift/example
mkdir -p target/swift/example
python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("swift/README.md").read_text(encoding="utf-8")
pairs = re.findall(r"```swift\n(.*?)```\n\n```text\n(.*?)```", page, re.DOTALL)
if len(pairs) != 1:
    message = "the page needs exactly 1 example with its output"
    raise SystemExit(message)
code, out = pairs[0]
Path("target/swift/example/main.swift").write_text(code, encoding="utf-8")
Path("target/swift/example/expected.txt").write_text(out, encoding="utf-8")
PY
diff -u target/swift/example/main.swift swift/Sources/RiceMathViewfactorExample/main.swift
swift build "${_flags[@]}" --product RiceMathViewfactorExample
target/swift/debug/RiceMathViewfactorExample > target/swift/example/actual.txt
diff -u target/swift/example/expected.txt target/swift/example/actual.txt
echo "Swift: all checks passed"
