#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/bin:$HOME/.local/opt/gnatcheck/gate-bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
_gate_src=${BASH_SOURCE[0]:-$0}
cd "${_gate_src%/*}/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }

missing_tool() { printf 'MISSING TOOL: %s\n' "$*" >&2; return 1; }

require_tool() {
  command -v "$1" >/dev/null 2>&1 || missing_tool "$1"
}

# Collect every missing executable before returning, even with set -e enabled.
require_tools() {
  local tool missing=0
  for tool in "$@"; do
    require_tool "$tool" || missing=1
  done
  return "$missing"
}

require_target() {
  local name="$1" installed line found=0
  if ! installed=$(rustup target list --installed 2>/dev/null); then
    missing_tool "rustup (cannot list installed Rust targets)"; return 1
  fi
  while IFS= read -r line || [ -n "$line" ]; do
    if [ "$line" = "$name" ]; then
      found=1
      break
    fi
  done <<EOF
$installed
EOF
  [ "$found" -eq 1 ] || missing_tool "$name"
}

check_workflow_actions_pinned() {
  local dir="$1" f line pin_re
  pin_re='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]*[[:alnum:]_.-]+(/[[:alnum:]_.-]+)+@[0-9a-fA-F]{40} # [[:graph:]]+[[:space:]]*$'
  [ -d "$dir" ] || return 0
  for f in "$dir"/*.yml "$dir"/*.yaml; do
    [ -f "$f" ] || continue
    while IFS= read -r line || [ -n "$line" ]; do
      [[ "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses: ]] || continue
      [[ "$line" =~ $pin_re ]] || fail "unpinned workflow action: $line"
    done < "$f"
  done
  return 0
}

# These are executables started by the gate or its called scripts, not Python build backends.
_missing=0
require_tools \
  aarch64-linux-gnu-gcc ar as awk basename bash c++ cargo cat cc clang-tidy cmp cobc cp \
  cppcheck cut diff dirname dotnet env eslint find fpm g++ gcc gfortran git gnatcheck \
  gnatformat gnatprove go gofmt gofumpt goimports golangci-lint gprbuild gprls grep head \
  jar java javac javadoc kotlinc ld ln make maturin mh_lint mh_metric mh_style mkdir \
  mkoctfile mktemp nm nice node octave perl perlcritic perltidy php pkg-config podchecker \
  prettier prove pyright python3 qemu-aarch64 R Rscript readelf readlink rm ruff rustc rustfmt \
  rustup sed sh sort staticcheck swift tail tar tee timeout touch tsc wine \
  x86_64-w64-mingw32-gcc || _missing=1
if command -v rustup >/dev/null 2>&1; then
  for _target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
    require_target "$_target" || _missing=1
  done
fi
if command -v perl >/dev/null 2>&1; then
  for _module in FFI::Platypus Test2::V0; do
    perl -M"$_module" -e1 >/dev/null 2>&1 || { missing_tool "$_module" || :; _missing=1; }
  done
fi
if command -v python3 >/dev/null 2>&1; then
  for _module in pytest yaml pip venv; do
    python3 -c "import $_module" >/dev/null 2>&1 || { missing_tool "$_module" || :; _missing=1; }
  done
fi
if command -v Rscript >/dev/null 2>&1; then
  for _module in testthat codetools; do
    Rscript -e "quit(status = if (requireNamespace(\"$_module\", quietly = TRUE)) 0 else 1)" \
      >/dev/null 2>&1 || { missing_tool "$_module" || :; _missing=1; }
  done
fi
if command -v php >/dev/null 2>&1; then
  php -r 'exit(extension_loaded("ffi") ? 0 : 1);' >/dev/null 2>&1 || { missing_tool 'PHP ffi' || :; _missing=1; }
fi
if command -v cargo >/dev/null 2>&1; then
  cargo fmt --version >/dev/null 2>&1 || { missing_tool rustfmt || :; _missing=1; }
  cargo clippy --version >/dev/null 2>&1 || { missing_tool clippy || :; _missing=1; }
fi
# Check the AUnit project before any compilation, using the same search folders as Ada.
_aunit_found=0
IFS=: read -r -a _gpr_dirs <<<"${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}${RICEMATH_GPR_DEFAULT_DIRS:-/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr}"
for _gpr_dir in "${_gpr_dirs[@]}"; do
  if [ -n "$_gpr_dir" ] && [ -f "$_gpr_dir/aunit.gpr" ]; then _aunit_found=1; break; fi
done
[ "$_aunit_found" -eq 1 ] || { missing_tool AUnit || :; _missing=1; }
unset _aunit_found _gpr_dirs _gpr_dir
[ "$_missing" -eq 0 ] || exit 1
unset _missing _target _module
export RICEMATH_REPO_TESTS=1

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "shared core copy: SNAPSHOT check (standard library) before Cargo"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "NOTICE: licence texts of the compiled crates are current (standard library check with cargo)"
python3 -I tools/third_party_notices.py --check

step "bibliography: register of sources and methods (standard-library check and its tests)"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check
python3 -I tools/bibliography_methods.py --check

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "workflow files are valid YAML with a jobs mapping (PyYAML check)"
python3 -I tools/check_workflow_yaml.py --self-test
python3 -I tools/check_workflow_yaml.py .github/workflows

step "install commands: no pinned pip or npm package versions (standard-library check)"
python3 -I tools/check_install_versions.py --self-test
python3 -I tools/check_install_versions.py

step "workflow actions are pinned by full commit hash"
check_workflow_actions_pinned .github/workflows

step "workflows: no retired macOS runner (macos-13, macos-14)"
if git grep -n -E 'macos-1[34]' -- .github/workflows; then
  fail "a workflow names a retired macOS runner (macos-13 or macos-14); use macos-15-intel or macos-15"
fi

step "npm.yml: publish only on npm-v tags from environment npm, dry run on manual runs (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
grep -q "tags: \['v\*'\]" .github/workflows/maven.yml
grep -q 'environment: maven-central' .github/workflows/maven.yml
! grep -E 'uses:[[:space:]]*ricemath/' .github/workflows/maven.yml
test "$(grep -c 'if: github.event_name == .push. && startsWith(github.ref, .refs/tags/v.)' .github/workflows/maven.yml)" -eq 1

step "wheels.yml: PyPI publish job on py-v tags (plain text check)"
python3 -I - .github/workflows/wheels.yml <<'PUBLISH_JOB'
import re
import sys
from pathlib import Path


def fail(message):
    print(f"gate: ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)


def jobs(lines):
    # A job is a two-space indented key under the top-level "jobs:" key.
    blocks = {}
    current = None
    in_jobs = False
    for line in lines:
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if re.match(r"^\S", line):
            in_jobs = False
            current = None
            continue
        if not in_jobs:
            continue
        matched = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if matched:
            current = matched.group(1)
            blocks[current] = []
        elif current is not None:
            blocks[current].append(line)
    return blocks


def check(path):
    try:
        text = Path(path).read_text(encoding="utf-8")
    except OSError as exc:
        fail(f"{path} cannot be read: {exc}")
    lines = text.splitlines()
    tags = [line for line in lines if re.match(r"^\s*tags:", line)]
    if tags != ["    tags: ['py-v*']"] and tags != ['    tags: ["py-v*"]']:
        fail("wheels.yml must trigger on tags py-v* only (no v* tag trigger)")
    if not any(re.match(r"^  workflow_dispatch:\s*$", line) for line in lines):
        fail("wheels.yml must keep workflow_dispatch")
    blocks = jobs(lines)
    if "publish" not in blocks:
        fail("wheels.yml has no publish job")
    publish = "\n".join(blocks["publish"])
    # A job whose artifacts are all named extra-* is not published, so publish need not wait for it.
    def only_extra(block):
        names = re.findall(r"^\s+name:\s*(\S.*?)\s*$", "\n".join(block), re.M)
        artifacts = [n for n in names if n.startswith(("wheels-", "extra-"))]
        return bool(artifacts) and all(n.startswith("extra-") for n in artifacts)

    build_jobs = [name for name in blocks if name != "publish" and not only_extra(blocks[name])]
    if not build_jobs:
        fail("wheels.yml has no build job")
    needs = re.search(r"^    needs:\s*(.+)$", publish, re.M)
    if needs is None:
        fail("publish job has no needs")
    needed = [item.strip() for item in needs.group(1).strip("[] ").split(",")]
    if not set(build_jobs) <= set(needed):
        fail("publish job does not need every build job")
    if "startsWith(github.ref, 'refs/tags/py-v')" not in publish:
        fail("publish job does not run only on refs/tags/py-v")
    if not re.search(r"^      url:\s*https://pypi\.org/p/pyrmathviewfactor\s*$", publish, re.M):
        fail("publish environment url does not name pyrmathviewfactor")
    if not re.search(r"^      name:\s*pypi\s*$", publish, re.M):
        fail("publish environment is not pypi")
    for name, block in blocks.items():
        if re.search(r"id-token:\s*write", "\n".join(block)) and name != "publish":
            fail(f"job {name} has id-token: write; only publish may have it")
    if not re.search(r"id-token:\s*write", publish):
        fail("publish job has no id-token: write")
    if "python/pyproject.toml" not in publish or "does not equal tag" not in publish:
        fail("publish job has no version check against the tag")
    if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
        fail("publish job does not publish with pypa/gh-action-pypi-publish")


check(sys.argv[1])
PUBLISH_JOB

step "Python version equals the crate version"
python3 -I - Cargo.toml python/pyproject.toml <<'PYTHON_VERSION'
import sys
import tomllib
from pathlib import Path

crate = tomllib.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["package"]["version"]
python = tomllib.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))["project"]["version"]
if python != crate:
    print(f"gate: ERROR: {sys.argv[2]} version {python} differs from {sys.argv[1]} version {crate}",
          file=sys.stderr)
    raise SystemExit(1)
PYTHON_VERSION

step "release files: CITATION.cff and .zenodo.json"
python3 -I - CITATION.cff .zenodo.json <<'RELEASE_FILES'
import json
import re
import sys
from pathlib import Path

OWNER_KEYS = ("orcid", "doi", "date-released")


def fail(message):
    print(f"gate: ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)


def unquote(value):
    text = value.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        return text[1:-1]
    return text


def parse_citation(text):
    # A field is a line key. A colon inside a quoted value is not another field.
    scalars = {}
    owners = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("- "):
            stripped = stripped[2:].strip()
        matched = re.fullmatch(r"([A-Za-z][A-Za-z0-9_-]*):[ \t]*(.*)", stripped)
        if matched is None:
            continue
        key, raw = matched.group(1), matched.group(2)
        value = unquote(raw)
        if key not in scalars:
            scalars[key] = value
        if key in OWNER_KEYS:
            owners.append((key, value))
    return scalars, owners


def check(citation_path, zenodo_path):
    try:
        citation_text = Path(citation_path).read_text(encoding="utf-8")
    except OSError as exc:
        fail(f"CITATION.cff cannot be read: {exc}")
    scalars, owners = parse_citation(citation_text)
    if scalars.get("cff-version") != "1.2.0":
        fail("CITATION.cff cff-version is not 1.2.0")
    title = scalars.get("title", "")
    if title == "":
        fail("CITATION.cff title is missing")
    if scalars.get("license") != "MIT OR Apache-2.0":
        fail('CITATION.cff license is not "MIT OR Apache-2.0"')
    for key, value in owners:
        if value != "":
            fail(f"CITATION.cff {key} is not empty")
    try:
        zenodo_text = Path(zenodo_path).read_text(encoding="utf-8")
        zenodo = json.loads(zenodo_text)
    except json.JSONDecodeError as exc:
        fail(f".zenodo.json is not JSON: {exc.msg}")
    except OSError as exc:
        fail(f".zenodo.json cannot be read: {exc}")
    if not isinstance(zenodo, dict):
        fail(".zenodo.json is not a JSON object")
    if zenodo.get("title") != title:
        fail(".zenodo.json title does not equal the CITATION.cff title")
    if zenodo.get("license") != "MIT OR Apache-2.0":
        fail('.zenodo.json license is not "MIT OR Apache-2.0"')
    if zenodo.get("doi") != "":
        fail(".zenodo.json doi is not empty")
    if zenodo.get("publication_date") != "":
        fail(".zenodo.json publication_date is not empty")
    creators = zenodo.get("creators")
    if not isinstance(creators, list) or len(creators) == 0:
        fail(".zenodo.json creators are missing")
    for index, creator in enumerate(creators):
        if not isinstance(creator, dict) or creator.get("orcid") != "":
            fail(f".zenodo.json creator {index} orcid is not empty")


if len(sys.argv) != 3:
    fail("release files check needs CITATION.cff and .zenodo.json")
check(sys.argv[1], sys.argv[2])
RELEASE_FILES

step "crates.io package: file list and size"
python3 -I - <<'CRATE_PACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile

FIXED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# The extra paths of the `include` list in Cargo.toml: each one is read by a test. A path that
# ends in "/" is a folder.
EXTRA = (
    "PLAN.md", "docs/guide/", "docs/c-api.md", "docs/excel.md", "docs/excel-xll.md", "docs/go.md",
    "docs/matlab.md", "docs/perl.md", "docs/python.md", "docs/wasm.md", "docs/metadata.toml",
    "docs/validation-report.json", "tools/gate.sh", "tools/oracle/README.md",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    print(f"gate: ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)


def allowed(path):
    if path in FIXED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    fail(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"crates.io package has a path that is not allowed: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"crates.io package does not have {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"crates.io package archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
CRATE_PACKAGE

step "crates.io package: tests run from the unpacked package (no python3, node or git)"
(
  # ricemath-core 0.1.3 is not on crates.io yet and cargo ignores [patch.crates-io] of a package, so
  # the core is patched by --config and copied into the unpacked folder. The copy is only for this test.
  _pkg_cfg='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
  _pkg_root=$PWD
  python3 -I -c "import pathlib, sys; [p.unlink() for p in pathlib.Path(sys.argv[1]).glob('ricemath-viewfactor-*.crate')]" "$_pkg_root/target/package" 2>/dev/null || true
  cargo package --no-verify --allow-dirty --offline --config "$_pkg_cfg" >/dev/null 2>&1 \
    || fail "cargo package failed"
  _pkg_files=("$_pkg_root"/target/package/ricemath-viewfactor-*.crate)
  [ "${#_pkg_files[@]}" -eq 1 ] || fail "expected one .crate file of ricemath-viewfactor, found ${#_pkg_files[@]}"
  _pkg_tmp=$(mktemp -d)
  trap 'python3 -I -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$_pkg_tmp"' EXIT
  tar -xzf "${_pkg_files[0]}" -C "$_pkg_tmp"
  _pkg_dir="$_pkg_tmp/$(basename "${_pkg_files[0]}" .crate)"
  mkdir -p "$_pkg_dir/vendor/generated"
  cp -R "$_pkg_root/vendor/generated/num-core" "$_pkg_dir/vendor/generated/num-core"
  _pkg_bin="$_pkg_tmp/bin"
  mkdir -p "$_pkg_bin"
  for _tool in cargo rustc cc gcc ld as ar; do
    _tool_path=$(command -v "$_tool" 2>/dev/null || true)
    [ -n "$_tool_path" ] || missing_tool "$_tool"
    ln -s "$_tool_path" "$_pkg_bin/$_tool"
  done
  mkdir -p "$_pkg_root/target/package-test"
  cd "$_pkg_dir"
  _pkg_out=$(env -i HOME="$HOME" PATH="$_pkg_bin" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" \
    RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_NET_OFFLINE=true \
    CARGO_TARGET_DIR="$_pkg_root/target/package-test" \
    "$_pkg_bin/cargo" test --offline --config "$_pkg_cfg" 2>&1) || { printf '%s\n' "$_pkg_out" | tail -40; fail "tests of the unpacked package failed"; }
  printf '%s\n' "$_pkg_out" | tail -3
  _pkg_n=$(printf '%s\n' "$_pkg_out" | awk '/^test result: ok\./ { n += $4 } END { print n + 0 }')
  [ "$_pkg_n" -gt 0 ] || fail "no test ran in the unpacked package"
  echo "unpacked package: $_pkg_n tests passed"
)

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "user-facing text has no plan rows, task names or work words (standard-library check)"
python3 -I tools/check_user_text.py

step "each public function has Usage, Examples, See also (and Errors) rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py --self-test
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No input: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then
  echo "No input: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then
  tsc -p tools/lint/tsconfig.lint.json
else
  echo "No input: no wasm/js JavaScript files for TypeScript checking"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark document: table coverage and README feature contract"
cargo test --offline --locked $J --bench batch

step "cargo test --features simd (AVX2 kernels, equal bits to the scalar kernels)"
cargo test --offline --locked $J --features simd --test batch
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings

step "ARM64 NEON kernels (clippy, and the batch tests under qemu-aarch64)"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch \
  --config 'target.aarch64-unknown-linux-gnu.linker="aarch64-linux-gnu-gcc"' \
  --config 'target.aarch64-unknown-linux-gnu.runner="qemu-aarch64 -L /usr/aarch64-linux-gnu"'

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated (tools/gen_capi.py --check)"
python3 -I tools/gen_capi.py --check
step "C library: propagate header is generated (tools/gen_capi_propagate.py --check)"
python3 -I tools/gen_capi_propagate.py --check
step "C library: each in-scope function of docs/uncertainty-scope.md has _u and _propagate forms"
python3 -I tools/check_uncertainty_scope.py
step "C library: measured exports are generated (tools/gen_capi_measured.py --check)"
python3 -I tools/gen_capi_measured.py --check
# The generator writes plain Rust text; the committed file is that text after rustfmt.
python3 -I tools/gen_capi_measured.py --print | rustfmt --edition 2024 | cmp - capi/src/measured.rs ||
  fail "capi/src/measured.rs is stale; run tools/gen_capi_measured.py and cargo fmt --all"

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-viewfactor-capi
mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_viewfactor_capi.a -lm -o target/capi/smoke
target/capi/smoke

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-viewfactor-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_viewfactor_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_viewfactor_capi.a -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_viewfactor_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "Java: javac -Xlint:all -Werror, replay and coverage tests with the C library, javadoc -Xdoclint:all"
mkdir -p target/java/classes target/java/test target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/viewfactor/*.java
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test java/src/test/java/*.java
for _jt in CoverageTest ReplayTest ErrorTest ThreadTest UncertainCoreTest UncertainAllTest PlainCallsTest DocsExampleTest; do
  java --enable-native-access=ALL-UNNAMED \
    -Dricemath.viewfactor.lib="$PWD/target/release/libricemath_viewfactor_capi.so" \
    -cp target/java/classes:target/java/test "$_jt"
done
unset _jt
javadoc -Xdoclint:all -Werror -quiet --release 22 -d target/java/doc -sourcepath java/src/main/java com.ricemath.viewfactor

step "Java: jar with the C library, replay from the jar with no library property, pom.xml"
_jv=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
_jp=$(uname -s | tr '[:upper:]' '[:lower:]' | sed 's/darwin/macos/')-$(uname -m | sed 's/arm64/aarch64/')
python3 - "$_jv" <<'PY'
import sys
import xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def need(tag):
    node = root.find("m:" + tag, ns)
    assert node is not None and (node.text or node.findall("*")), "pom.xml lacks " + tag
    return node
for tag in ("groupId", "artifactId", "version", "name", "description", "url", "licenses", "developers", "scm"):
    need(tag)
assert need("version").text == sys.argv[1], "pom.xml version differs from Cargo.toml"
assert len(root.findall("m:licenses/m:license", ns)) == 2, "pom.xml needs two licences"
assert root.find("m:dependencies", ns) is None, "pom.xml has a dependency"
PY
rm -rf target/java/jar target/java/jartest
mkdir -p "target/java/jar/native/$_jp" target/java/jartest
cp target/release/libricemath_viewfactor_capi.so "target/java/jar/native/$_jp/"
jar --create --file target/java/ricemath-viewfactor.jar -C target/java/classes . -C target/java/jar native
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-viewfactor.jar -d target/java/jartest java/src/test/java/*.java
for _jt in CoverageTest ReplayTest ErrorTest ThreadTest PlatformTest UncertainCoreTest; do
  env -u RICEMATH_VIEWFACTOR_LIB LD_LIBRARY_PATH= java --enable-native-access=ALL-UNNAMED \
    -cp target/java/ricemath-viewfactor.jar:target/java/jartest "$_jt"
done
unset _jt _jv _jp

step "C#: dotnet build with no package source, dotnet format, replay and coverage tests with the C library"
dotnet restore csharp/tests/RiceMath.Viewfactor.Tests.csproj --source "" >/dev/null
dotnet build csharp/tests/RiceMath.Viewfactor.Tests.csproj -c Release --no-restore -warnaserror
dotnet format csharp/tests/RiceMath.Viewfactor.Tests.csproj --verify-no-changes --no-restore
RICEMATH_VIEWFACTOR_LIB="$PWD/target/release/libricemath_viewfactor_capi.so" \
  dotnet target/csharp/bin/RiceMath.Viewfactor.Tests/Release/net10.0/RiceMath.Viewfactor.Tests.dll

step "C#: NuGet package for this platform, checks, replay against the package from a local folder only"
bash csharp/pack.sh
_cv=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) _nr=linux-x64 ;;
  Linux-aarch64) _nr=linux-arm64 ;;
  Darwin-x86_64) _nr=osx-x64 ;;
  Darwin-arm64) _nr=osx-arm64 ;;
esac
test -n "$_nr"
python3 -I csharp/tools/check_nuget_package.py "target/csharp/pkg/RiceMath.Viewfactor.$_cv.nupkg" Cargo.toml "$_nr"
python3 -I csharp/tools/check_nuget_workflow.py --self-test
python3 -I csharp/tools/check_nuget_workflow.py .github/workflows/nuget.yml
unset _cv _nr

step "WebAssembly: example of docs/wasm.md, output as in the document"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-viewfactor-wasm
mkdir -p target/wasm-example
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm-example/example.expected
test -s target/wasm-example/example.expected
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm > target/wasm-example/example.actual
diff -u target/wasm-example/example.expected target/wasm-example/example.actual

step "WebAssembly: npm page wasm/js/README.md, example output, sections and links"
node --test wasm/tests/readme.mjs

step "WebAssembly: { value, stdDev } records against tests/data/uncertain_reference.tsv"
node --test wasm/tests/uncertain.mjs

step "WebAssembly: polygonViewFactor against tests/fixtures/polygon.tsv"
node --test wasm/tests/polygon.mjs

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
# A factory home can leave ~/.cache/go-build present but not writable.
if [ -z "${GOCACHE:-}" ]; then
  _gocache="$HOME/.cache/go-build"
  if [ -e "$_gocache" ] && [ ! -w "$_gocache" ]; then
    export GOCACHE="${TMPDIR:-/tmp}/ricemath-go-build"
  elif [ ! -e "$_gocache" ] && ! mkdir -p "$_gocache" 2>/dev/null; then
    export GOCACHE="${TMPDIR:-/tmp}/ricemath-go-build"
  fi
  unset _gocache
fi
if [ -n "${GOCACHE:-}" ]; then
  mkdir -p "$GOCACHE"
fi

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for fixture in go/testdata/fixtures/*; do
  original="tests/fixtures/${fixture##*/}"
  cmp -s "$fixture" "$original" || fail "$fixture differs from $original"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-${TMPDIR:-/tmp}/golangci-lint-cache}" golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  git archive --format=tar HEAD go > "$tmp/go.tar"
  tar -xf "$tmp/go.tar" -C "$tmp"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/viewfactor
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)

step "Fortran: generated sources, fpm tests and the example of fortran/README.md"
require_tool gfortran
require_tool fpm
python3 -I fortran/gen.py --check
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  cp -r fortran/fpm.toml fortran/src fortran/test fortran/example "$tmp/"
  lib="$PWD/target/release"
  export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  export RICEMATH_FIXTURES="$PWD/tests/fixtures"
  export RICEMATH_UNCERTAIN_REFERENCE="$PWD/tests/data/uncertain_reference.tsv"
  fortran_flags=(-C "$tmp" --flag "-Wall -Wextra -Wno-compare-reals -Wno-unused-dummy-argument -Werror"
    --c-flag "-Wall -Wextra -Werror -I$PWD/capi/include" --link-flag "-L$lib")
  timeout 300 fpm test "${fortran_flags[@]}"
  timeout 300 fpm run --example quickstart "${fortran_flags[@]}" > "$tmp/quickstart.log"
  python3 -I - fortran/README.md fortran/example/quickstart.f90 "$tmp/quickstart.log" <<'FORTRAN_EXAMPLE'
import sys
from pathlib import Path

page, code, log = (Path(name).read_text(encoding="utf-8") for name in sys.argv[1:4])
# fpm writes its own progress lines around the output of the program.
output = "".join(line + "\n" for line in log.splitlines()
                 if line.startswith(("plate to plate:", "outer sphere", "invalid_input:")))
if f"```fortran\n{code}```" not in page or not output or f"```text\n{output}```" not in page:
    print("gate: ERROR: the example of fortran/README.md differs from the program", file=sys.stderr)
    raise SystemExit(1)
FORTRAN_EXAMPLE
  python3 -I - fortran/README.md <<'FORTRAN_PAGE'
import sys
from pathlib import Path

page = Path(sys.argv[1]).read_text(encoding="utf-8")
head, _, later = page.partition("\n## Uncertain numbers\n")
words = ("uncertain", "std_dev", "standard deviation")
ok = bool(later) and not any(w in head.lower() for w in words)
ok = ok and "rm_viewfactor_note_text" in later and "near_limit" in later
ok = ok and "Plain calls do not change." in later and "! Plain call." in later
ok = ok and "! Uncertain call" in later
if not ok:
    print("gate: ERROR: the Fortran page does not show the plain call first", file=sys.stderr)
    raise SystemExit(1)
FORTRAN_PAGE
)

step "COBOL: generated copybooks, uncertain table test, examples and the page"
require_tool cobc
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash tools/cobol_uncertain.sh
cobol_tmp=$(mktemp -d)
python3 -I cobol/gen.py --cases-data "$cobol_tmp/data-cases.bin"
cobc -x -free -fstatic-call -Icobol/copy -o "$cobol_tmp/test-data" cobol/test/test-data.cob \
  target/release/libricemath_viewfactor_capi.a -lm -ldl -lpthread
"$cobol_tmp/test-data" "$cobol_tmp/data-cases.bin" || fail "COBOL: test-data replay failed"
cobc -x -free -fstatic-call -Icobol/copy -o "$cobol_tmp/offset" cobol/example/offset.cob \
  target/release/libricemath_viewfactor_capi.a -lm -ldl -lpthread
"$cobol_tmp/offset" > "$cobol_tmp/offset.out"
python3 -I - cobol/README.md cobol/example/offset.cob "$cobol_tmp/offset.out" <<'OFFSET_PAGE' \
  || fail "COBOL: the page differs from the offset example or its output"
import sys
page, code, out = (open(p, encoding="utf-8").read() for p in sys.argv[1:])
if f"```cobol\n{code}```" not in page or f"```text\n{out}```" not in page:
    sys.exit(1)
OFFSET_PAGE
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1])' "$cobol_tmp"

. ada/gate.sh

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python: public names have complete types (pyright --verifytypes, 100 percent)"
require_tool pyright
verify_out=$(PYTHONPATH=python pyright --verifytypes pyrmathviewfactor --ignoreexternal 2>&1) ||
  { printf '%s\n' "$verify_out"; fail "pyright --verifytypes reports errors in the public Python types"; }
printf '%s\n' "$verify_out" | grep -q '^Type completeness score: 100%$' ||
  { printf '%s\n' "$verify_out"; fail "the Python public types are not 100 percent complete"; }
printf '%s\n' "$verify_out" | tail -n 1
unset verify_out

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-viewfactor-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_VIEWFACTOR_LIB="$PWD/target/release/libricemath_viewfactor_capi.so" RICEMATH_VIEWFACTOR_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: pyo3 module (python/pyo3): fmt, build, clippy, error-map and parity tests"
{
  (cd python/pyo3 && cargo fmt --check && cargo build --offline --locked $J --release &&
    cargo clippy --offline --locked $J --all-targets -- -D warnings)
  rm -rf target/pyo3-dev
  mkdir -p target/pyo3-dev
  cp python/pyo3/target/release/lib_native_pyo3.so target/pyo3-dev/_native_pyo3.abi3.so
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_VIEWFACTOR_PYO3="$PWD/target/pyo3-dev" \
    RICEMATH_VIEWFACTOR_LIB="$PWD/target/release/libricemath_viewfactor_capi.so" \
    timeout 60 python3 -m pytest -q -p no:cacheprovider -rs python/tests/test_pyo3_errors.py \
    python/tests/test_pyo3_parity.py python/tests/test_import_switch.py
}

step "Python: wheel build (maturin, pyo3 abi3), install and replay through the pyo3 module"
{
  rm -rf target/wheels target/wheel-venv target/wheel-run
  ./tools/python/stage_licences.sh
  (cd python && maturin build --quiet --release --offline --locked $J -o ../target/wheels)
  python3 -I tools/python/check_wheel_licences.py target/wheels
  wheels=(target/wheels/pyrmathviewfactor-0.1.2-cp311-abi3-*.whl)
  [ "${#wheels[@]}" -eq 1 ] && [ -f "${wheels[0]}" ] || fail "expected exactly one pyrmathviewfactor-0.1.2-cp311-abi3-*.whl in target/wheels"
  [ "$(find target/wheels -name '*.whl' | wc -l)" -eq 1 ] || fail "target/wheels holds more than one wheel"
  wheel_files=$(python3 -m zipfile -l "${wheels[0]}")
  grep -q '^pyrmathviewfactor/_native_pyo3\.abi3\.so ' <<<"$wheel_files" ||
    fail "wheel does not hold the abi3 pyo3 module pyrmathviewfactor/_native_pyo3.abi3.so"
  for f in __init__.py _common.py _errors.py _functions.py _native.py __init__.pyi py.typed; do
    grep -q "^pyrmathviewfactor/$f " <<<"$wheel_files" || fail "wheel does not hold the ctypes layer file pyrmathviewfactor/$f"
  done
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip --disable-pip-version-check --quiet install --no-deps --no-index "${wheels[0]}"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_VIEWFACTOR_LIB RICEMATH_VIEWFACTOR_PYO3 PYTHONPATH
    "$OLDPWD/target/wheel-venv/bin/python" -I -c '
import sys
import pyrmathviewfactor as m
native = sys.modules.get("pyrmathviewfactor._native_pyo3")
ok = "site-packages" in m.__file__ and m.BACKEND == "pyo3" and native is not None
ok = ok and "site-packages" in native.__file__
ok = ok and m.reciprocity(0.5, 1.0, 2.0).hex() == native.reciprocity(0.5, 1.0, 2.0).hex()
sys.exit(not ok)' || fail "the installed wheel does not use the compiled module pyrmathviewfactor._native_pyo3"
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_VIEWFACTOR_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      RICEMATH_VIEWFACTOR_BACKEND=pyo3 timeout 60 "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider \
      "$OLDPWD/python/tests/test_replay.py"
  )
}

step "Python: source package (maturin sdist) holds the Rust sources, the lock file and the licences, and no built library"
{
  python3 -I tools/gen_keep.py --check
  rm -rf target/sdist-out
  (cd python && maturin sdist --out ../target/sdist-out)
  python3 -I tools/python/sdist_add_vendor.py target/sdist-out vendor/generated/num-core
  python3 -I - target/sdist-out <<'SDIST_CONTENT'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathviewfactor-*.tar.gz"))
if len(archives) != 1:
    raise SystemExit("gate: ERROR: expected one source package in target/sdist-out")
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
for banned in (".so", ".dylib", ".dll", ".a", ".lib", ".pyd"):
    found = [n for n in names if n.endswith(banned)]
    if found:
        raise SystemExit(f"gate: ERROR: the source package holds a built file: {found}")
for part in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
             "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE",
             "vendor/generated/num-core/Cargo.toml"):
    if part not in names:
        raise SystemExit(f"gate: ERROR: the source package has no {part}")
SDIST_CONTENT
  # The package is unpacked in an empty folder, with no file copied into it: the shared number
  # crate must be there, and the pyo3 manifest must build from there.
  python3 -I - target/sdist-out <<'SDIST_CRATE'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathviewfactor-*.tar.gz"))
if len(archives) != 1:
    raise SystemExit("gate: ERROR: expected one source package in target/sdist-out")
with tarfile.open(archives[0]) as tar:
    names = tar.getnames()
if not any(n.endswith("/vendor/generated/num-core/Cargo.toml") for n in names):
    raise SystemExit("gate: ERROR: the source package does not hold vendor/generated/num-core/Cargo.toml")
SDIST_CRATE
  unpack_dir=$(mktemp -d)
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' \
    target/sdist-out/pyrmathviewfactor-*.tar.gz "$unpack_dir"
  # no copy: the unpacked tree is only built, never edited
  (cd "$unpack_dir"/pyrmathviewfactor-* && CARGO_NET_OFFLINE=true cargo check --offline --quiet --manifest-path python/pyo3/Cargo.toml) \
    || fail "the unpacked source package does not build its pyo3 module"
  python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$unpack_dir"
  timeout 120 env CARGO_NET_OFFLINE=true bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
  (cd python/pyo3 && cargo check --offline --locked --no-default-features --features free-threaded)
}

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  rc=0
  out=$(podchecker -warnings -warnings "$f" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then
    printf '%s\n' "$out"
    exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if grep -rn '## no critic' perl | grep -vE '## no critic \([A-Za-z:]+\) -- .+'; then
  echo "A '## no critic' line needs a policy name and a ' -- ' reason"
  exit 1
fi

step "Perl: perltidy -st shows no change"
for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-viewfactor-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-viewfactor-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_VIEWFACTOR_LIB="$PWD/target/release/libricemath_viewfactor_capi.so" RICEMATH_VIEWFACTOR_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone tarball (dist, unpack outside the repository, make test)"
perl_lib="$PWD/target/release/libricemath_viewfactor_capi.so"
perl_build=$(mktemp -d)
perl_unpack=$(mktemp -d)
cp -R perl/. "$perl_build/"
(cd "$perl_build" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$perl_build/Math-RiceMath-Viewfactor-v0.1.2.tar.gz" -C "$perl_unpack"
(cd "$perl_unpack/Math-RiceMath-Viewfactor-v0.1.2" && perl Makefile.PL && RICEMATH_VIEWFACTOR_LIB="$perl_lib" make test)
# Given no library and no variable, when make test runs, then it passes and names the reason.
(cd "$perl_unpack/Math-RiceMath-Viewfactor-v0.1.2" \
  && env -u RICEMATH_VIEWFACTOR_LIB -u RICEMATH_VIEWFACTOR_RESULTS -u LD_LIBRARY_PATH make test) \
  > "$perl_unpack/no-library.log" 2>&1 || { cat "$perl_unpack/no-library.log"; fail "Perl tarball tests fail without the C library"; }
cat "$perl_unpack/no-library.log"
grep -q 'skipped: C library not found: set RICEMATH_VIEWFACTOR_LIB' "$perl_unpack/no-library.log" \
  || fail "Perl tarball tests do not print the library skip reason"

step "R: build and install r/ into a temporary library, then testthat"
require_tool Rscript
require_tool R
Rscript -e 'quit(status = if (requireNamespace("testthat", quietly = TRUE)) 0 else 1)' >/dev/null 2>&1 || missing_tool testthat
cargo build --offline --locked $J --release -p ricemath-viewfactor-capi
r_build=$(mktemp -d)
r_lib=$(mktemp -d)
cp -R r/. "$r_build/"
RICEMATH_VIEWFACTOR_INCLUDE="$PWD/capi/include" RICEMATH_VIEWFACTOR_LIBDIR="$PWD/target/release" R CMD INSTALL -l "$r_lib" "$r_build"
R_LIBS="$r_lib" RICEMATH_VIEWFACTOR_FIXTURES="$PWD/tests/fixtures/values.tsv" \
  Rscript -e 'library(testthat); library(ricemathviewfactor); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'

step "MATLAB: generated files match the C header"
matlab_start=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rn --include='*.m' 'mh:ignore_style' matlab | grep -vE 'mh:ignore_style -- [^[:space:]].*'; then
  echo "MATLAB style exceptions need a reason"; exit 1
fi
if grep -rn --include='*.m' 'pragma Justify' matlab | grep -vE 'Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);'; then
  echo "MATLAB metric exceptions need a metric and a reason"; exit 1
fi
step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
OCTAVE_INC=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$OCTAVE_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$OCTAVE_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-viewfactor-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_viewfactor_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_viewfactor_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-viewfactor-wasm --example fixture_results -- --c-abi > target/matlab/fixture_results.tsv
RICEMATH_VIEWFACTOR_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB steps: %s seconds\n' "$((SECONDS - matlab_start))"
excel_start=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "No input: excel/tools/addin.mjs is not present"
fi
step "Excel: generated _U table and XLL list, plain pages first"
node tools/gen_excel_uncertain.mjs --check
python3 -I - docs/excel.md docs/excel-xll.md <<'EXCEL_PAGES'
import sys
from pathlib import Path

for name in sys.argv[1:]:
    page = Path(name).read_text(encoding="utf-8")
    head, _, later = page.partition("\n## Numbers with an uncertainty\n")
    words = ("uncertain", "std_dev", "standard deviation")
    ok = bool(later) and not any(w in head.lower() for w in words)
    ok = ok and "Existing formulas do not change" in later and "_U(" in later
    if not ok:
        print(f"gate: ERROR: {name} does not show the plain call first", file=sys.stderr)
        raise SystemExit(1)
EXCEL_PAGES
# tsc of the Excel sources and tests runs in tools/lint.sh (gate step 53).
step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'CHECK'
from pathlib import Path
import re
import sys
bad = False
for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for line_number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", line
        ):
            print(f"{path}:{line_number}: eslint exception needs a rule and a -- reason")
            bad = True
sys.exit(int(bad))
CHECK
if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  fail "required Node module typescript-eslint is missing"
fi
require_tool eslint
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
require_tool prettier
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "No input: excel/manifest.xml is not present"
fi
step "Excel: custom functions under Node over the wasm module"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-viewfactor-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm target/wasm/
cargo run --offline --locked $J --quiet -p ricemath-viewfactor-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_viewfactor_wasm.wasm target/wasm/fixture_results.tsv
RICEMATH_VIEWFACTOR_WASM="$PWD/target/wasm/ricemath_viewfactor_wasm.wasm" RICEMATH_VIEWFACTOR_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "No input: excel/tools/addin.mjs is not present"
fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_start))"
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
xll_start=$SECONDS
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-viewfactor-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-viewfactor-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_viewfactor_capi.a"
# Rust std calls WaitOnAddress. Define the three symbols in this image so the
# link does not import api-ms-win-core-synch-l1-2-0.dll (LoadLibrary error 126).
cat > target/xll/synch_compat.c << 'EOF'
#include <stddef.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
typedef int (__stdcall *wait_fn)(volatile void *, void *, size_t, unsigned long);
typedef void (__stdcall *wake_fn)(void *);
int __stdcall WaitOnAddress(volatile void *address, void *compare, size_t size, unsigned long milliseconds);
void __stdcall WakeByAddressAll(void *address);
void __stdcall WakeByAddressSingle(void *address);
static FARPROC lookup(const char *name) {
    HMODULE base = GetModuleHandleA("kernelbase.dll");
    if (base == NULL) { base = LoadLibraryA("kernelbase.dll"); }
    return base == NULL ? NULL : GetProcAddress(base, name);
}
int __stdcall WaitOnAddress(volatile void *address, void *compare, size_t size, unsigned long milliseconds) {
    FARPROC slot = lookup("WaitOnAddress");
    wait_fn function = NULL;
    if (slot == NULL) { return 0; }
    memcpy(&function, &slot, sizeof(function));
    return function(address, compare, size, milliseconds);
}
void __stdcall WakeByAddressAll(void *address) {
    FARPROC slot = lookup("WakeByAddressAll");
    wake_fn function = NULL;
    if (slot == NULL) { return; }
    memcpy(&function, &slot, sizeof(function));
    function(address);
}
void __stdcall WakeByAddressSingle(void *address) {
    FARPROC slot = lookup("WakeByAddressSingle");
    wake_fn function = NULL;
    if (slot == NULL) { return; }
    memcpy(&function, &slot, sizeof(function));
    function(address);
}
EOF
"$XLL_CC" -std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -c -o target/xll/synch_compat.o target/xll/synch_compat.c
# Keep the XLL and harness independent of a separate MinGW GCC runtime DLL.
$XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" target/xll/synch_compat.o $NATIVE -o target/xll/ricemath_viewfactor.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c "$XLL_LIB" target/xll/synch_compat.o $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE="$(dirname "$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")")/include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c -- \
  --target=x86_64-w64-mingw32 -std=c11 -idirafter "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-viewfactor-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_viewfactor.xll target/xll/fixture_results.tsv tests/fixtures
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_start))"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: plain words, Languages line, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
