#!/usr/bin/env bash
# COBOL uncertain entries: generated files, the table test, the example and the old examples.
# Usage: tools/cobol_uncertain.sh   (needs cobc and the built C library in target/release)
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
python3 -I cobol/gen.py --check
python3 -I cobol/gen_uncertain.py --check
lib=target/release/libricemath_viewfactor_capi.a
[ -f "$lib" ] || cargo build --offline --release --manifest-path capi/Cargo.toml
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
build() { cobc -x -free -fstatic-call -Icobol/copy -Icobol/test -o "$1" "$2" "$lib" -lm -ldl -lpthread 2>"$tmp/cobc.log" || { cat "$tmp/cobc.log" >&2; exit 1; }; }
build "$tmp/test-uncertain" cobol/test/test-uncertain.cob
python3 -I cobol/gen_uncertain.py --cases "$tmp/cases.bin"
"$tmp/test-uncertain" "$tmp/cases.bin"
build "$tmp/quickstart" cobol/example/quickstart.cob
"$tmp/quickstart" > "$tmp/quickstart.out"
build "$tmp/uncertain" cobol/example/uncertain.cob
"$tmp/uncertain" > "$tmp/uncertain.out"
cat "$tmp/uncertain.out"
python3 -I - cobol/README.md cobol/example/quickstart.cob "$tmp/quickstart.out" cobol/example/uncertain.cob "$tmp/uncertain.out" <<'CHECK'
import sys
page, quick, quick_out, unc, unc_out = (open(p, encoding="utf-8").read() for p in sys.argv[1:])
for what, code, out in (("quickstart", quick, quick_out), ("uncertain", unc, unc_out)):
    if f"```cobol\n{code}```" not in page or f"```text\n{out}```" not in page:
        sys.exit(f"cobol/README.md differs from the {what} example or its output")
head = page.split("## Uncertain numbers")[0]
if "uncertain" in head.lower() or "std_dev" in head:
    sys.exit("the COBOL page must not mention uncertainty before its own section")
for need in ("Plain calls do not change.", "near_limit", "PARALLEL-RECTANGLES-U"):
    if need not in page.split("## Uncertain numbers")[1]:
        sys.exit(f"the uncertain section lacks: {need}")
CHECK
