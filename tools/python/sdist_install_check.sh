#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the Python source package in a new virtual environment with no built C library,
# checks that the ctypes layer loads the module file, then runs the replay test on it.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
dist=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
shopt -s nullglob
archives=("$dist"/pyrmathviewfactor-*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "expected one pyrmathviewfactor-*.tar.gz in $dist" >&2; exit 1; }
tmp=$(mktemp -d)
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$tmp"' EXIT
unset RICEMATH_VIEWFACTOR_LIB RICEMATH_VIEWFACTOR_PYO3 PYTHONPATH
python3 -m venv --system-site-packages "$tmp/venv"
py="$tmp/venv/bin/python"
[ -x "$py" ] || py="$tmp/venv/Scripts/python.exe"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip --disable-pip-version-check --quiet install --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program: unpack, build the wheel offline, install it.
  mkdir "$tmp/src"
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' \
    "${archives[0]}" "$tmp/src"
  (cd "$tmp/src"/pyrmathviewfactor-* && maturin build --quiet --release --offline -o "$tmp/wheels")
  "$py" -m pip --disable-pip-version-check --quiet install --no-deps --no-index "$tmp"/wheels/pyrmathviewfactor-*.whl
fi
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$site/pyrmathviewfactor/_lib" ]; then
  echo "sdist_install_check: _lib/ exists in the install" >&2
  exit 1
fi
mkdir "$tmp/run"
cd "$tmp/run"
"$py" -I -c '
from pathlib import Path
import pyrmathviewfactor
from pyrmathviewfactor import _native
module = _native.module_file()
loaded = getattr(_native.LIB, "_name", "")
if module is None or module.resolve() != Path(loaded).resolve():
    raise SystemExit(f"the ctypes layer did not load the module file: {module} / {loaded}")
' || { echo "sdist_install_check: the ctypes layer did not load the module file" >&2; exit 1; }
RICEMATH_VIEWFACTOR_RESULTS="$results" PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider --rootdir . "$root/python/tests/test_replay.py"
