#!/usr/bin/env bash
# Sourced by tools/gate.sh after the Go steps.
# Ada foundation begin
ada_build="$PWD/target/ada"
export RICEMATH_ADA_BUILD="$ada_build"
# The AUnit project and the GNAT project folders. The defaults are kept; the system folders are added.
# RICEMATH_GPR_DEFAULT_DIRS replaces the default folders only in the gate's own regression test.
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}${RICEMATH_GPR_DEFAULT_DIRS:-/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr}"

# The gnatcheck wrapper lives in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi

step "Ada: build with warnings as errors"
command -v gprbuild >/dev/null 2>&1 || fail "required tool gprbuild is missing (Ada build and AUnit tests)"
nice -n 10 gprbuild -p -j2 -P ada/ricemath_viewfactor.gpr

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  nice -n 10 gnatformat --check -P ada/ricemath_viewfactor.gpr
  nice -n 10 gnatformat --check --no-project ada/tests/*.ads ada/tests/*.adb
else
  printf 'SKIPPED: gnatformat\n'
fi

step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  # The rules file path is read from the project folder, so it is absolute. The findings are in
  # gnatcheck.out, not on the screen: print them when the exit code is not 0.
  rm -f "$ada_build/gnatcheck.out"
  gnatcheck_status=0
  nice -n 10 gnatcheck -P ada/ricemath_viewfactor.gpr -U \
    -o "$ada_build/gnatcheck.out" \
    -rules -from="$PWD/ada/gnatcheck.rules" || gnatcheck_status=$?
  if [ "$gnatcheck_status" -ne 0 ]; then
    [ -f "$ada_build/gnatcheck.out" ] && cat "$ada_build/gnatcheck.out"
    fail "gnatcheck exit code $gnatcheck_status (findings above, or the tool messages)"
  fi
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
command -v gprls >/dev/null 2>&1 || fail "required tool gprls is missing (GNAT tools for the AUnit tests)"
# gprls -s needs built ALI files, so the probe looks for the AUnit project file on GPR_PROJECT_PATH.
aunit_found=0
IFS=: read -r -a _gpr_dirs <<<"$GPR_PROJECT_PATH"
for _gpr_dir in "${_gpr_dirs[@]}"; do
  if [ -n "$_gpr_dir" ] && [ -f "$_gpr_dir/aunit.gpr" ]; then aunit_found=1; break; fi
done
[ "$aunit_found" -eq 1 ] ||
  fail "required tool AUnit is missing: no aunit.gpr on GPR_PROJECT_PATH=$GPR_PROJECT_PATH"
# A clean build folder for the tests: gprbuild does not build again when only a switch changes.
rm -rf "$ada_build/tests" "$ada_build/bin"
nice -n 10 gprbuild -p -j2 -P ada/tests/tests.gpr
# The test program reads its fixtures from the repository root, where this gate runs. It sets a
# failed exit status when a test fails, and set -e stops the gate on that status.
timeout 60 "$ada_build/bin/run_tests"
# Ada foundation end

step "Ada: gate regression tests and clean source tree"
node --test ada/tests/gate_steps.mjs

