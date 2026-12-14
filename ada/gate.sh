#!/usr/bin/env bash
# Sourced by tools/gate.sh after the Go steps.
# Ada foundation begin
ada_build="$PWD/target/ada"
export RICEMATH_ADA_BUILD="$ada_build"

step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/ricemath_viewfactor.gpr
else
  printf 'SKIPPED: gprbuild\n'
fi

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  nice -n 10 gnatformat --check -P ada/ricemath_viewfactor.gpr
  nice -n 10 gnatformat --check --no-project ada/tests/*.ads ada/tests/*.adb
else
  printf 'SKIPPED: gnatformat\n'
fi

step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  nice -n 10 gnatcheck -P ada/ricemath_viewfactor.gpr -U \
    -o "$ada_build/gnatcheck.out" \
    -rules -from=ada/gnatcheck.rules
else
  printf 'SKIPPED: gnatcheck\n'
fi

step "Ada: gnatprove level 2, silver"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_viewfactor.gpr -j2 \
    --level=2 --mode=silver --checks-as-errors=on --warnings=error
else
  printf 'SKIPPED: gnatprove\n'
fi

step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1 && command -v gprls >/dev/null 2>&1 &&
   gprls -P ada/tests/tests.gpr -s >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/tests/tests.gpr
  timeout 60 "$ada_build/bin/run_tests"
else
  printf 'SKIPPED: AUnit\n'
fi
# Ada foundation end

step "Ada: gate regression tests and clean source tree"
node --test ada/tests/gate_steps.mjs

