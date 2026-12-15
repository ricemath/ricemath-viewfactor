#!/usr/bin/env bash
# Run from Alire or from the repository root. All output stays in target/ada.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
export RICEMATH_ADA_BUILD="${RICEMATH_ADA_BUILD:-$PWD/target/ada}"
nice -n 10 gprbuild -p -j2 -P ada/tests/tests.gpr
timeout 60 "$RICEMATH_ADA_BUILD/bin/run_tests"
