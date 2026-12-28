#!/usr/bin/env bash
# Gate of the PHP package: generator check, build of the C library, syntax check, tests and the example of the page.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the extension ffi is not loaded" >&2; exit 1; }

echo "PHP: the generated files are up to date"
python3 -I tools/gen_php.py --check

echo "PHP: build of the C library"
cargo build --release --offline --locked -p ricemath-viewfactor-capi
mkdir -p target/php
export RICEMATH_VIEWFACTOR_LIB="$PWD/target/release/libricemath_viewfactor_capi.so"
test -f "$RICEMATH_VIEWFACTOR_LIB"

echo "PHP: syntax check"
while IFS= read -r _f; do php -l "$_f" >/dev/null; done < <(find php -name '*.php' | sort)

# The replay data is in tests/fixtures/, the same files that the Java replay reads: no command makes it.
test -s tests/fixtures/values.tsv
test -s tests/fixtures/values_f32.tsv

for _t in coverage replay errors loader page; do
  echo "PHP: test $_t"
  php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr "php/tests/$_t.php"
done
unset _f _t
echo "PHP: ok"
