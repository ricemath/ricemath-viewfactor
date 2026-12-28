#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the examples of the page.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$(readlink -f "$0")")/.."

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-viewfactor-capi
_lib="$PWD/target/release/libricemath_viewfactor_capi.so"
[ -f "$_lib" ] || { echo "Visual Basic: $_lib was not built" >&2; exit 1; }

# The replay data is in tests/fixtures/ and tests/data/ (the same files as the C# tests); no step writes it.
rm -rf target/vb
mkdir -p target/vb/nosrc target/vb/examples
_nosrc="$PWD/target/vb/nosrc"

echo "Visual Basic: restore with no package source, build with warnings as errors"
for _p in vb/tests/RiceMath.Viewfactor.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$_p" -p:RestoreSources="$_nosrc" >/dev/null
  dotnet build "$_p" -c Release --no-restore -warnaserror
done

echo "Visual Basic: tests"
RICEMATH_VIEWFACTOR_LIB="$_lib" \
  dotnet target/vb/bin/RiceMath.Viewfactor.Vb.Tests/Release/net10.0/RiceMath.Viewfactor.Vb.Tests.dll

echo "Visual Basic: examples of the page"
python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("vb/README.md").read_text(encoding="utf-8")
pairs = re.findall(r"```vb\n(.*?)```\n\n```text\n(.*?)```", page, re.DOTALL)
if len(pairs) < 2:
    message = "the page needs at least 2 examples with their output"
    raise SystemExit(message)
if pairs[0][0] != Path("vb/example/Program.vb").read_text(encoding="utf-8"):
    message = "the first example of the page is not vb/example/Program.vb"
    raise SystemExit(message)
root = Path.cwd()
project = f"""<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <UseAppHost>false</UseAppHost>
    <OptionStrict>On</OptionStrict>
    <OptionExplicit>On</OptionExplicit>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="{root}/csharp/src/RiceMath.Viewfactor.csproj" />
  </ItemGroup>
</Project>
"""
for i, (code, out) in enumerate(pairs):
    folder = root / "target/vb/examples" / f"e{i}"
    folder.mkdir(parents=True)
    (folder / "Program.vb").write_text(code, encoding="utf-8")
    (folder / "E.vbproj").write_text(project, encoding="utf-8")
    (folder / "expected.txt").write_text(out, encoding="utf-8")
(root / "target/vb/examples/count").write_text(str(len(pairs)), encoding="utf-8")
PY
_n=$(cat target/vb/examples/count)
for ((_i = 0; _i < _n; _i++)); do
  _d="target/vb/examples/e$_i"
  dotnet restore "$_d/E.vbproj" -p:RestoreSources="$_nosrc" >/dev/null
  dotnet build "$_d/E.vbproj" -c Release --no-restore -warnaserror -o "$_d/out" >/dev/null
  RICEMATH_VIEWFACTOR_LIB="$_lib" dotnet "$_d/out/E.dll" > "$_d/actual.txt"
  diff -u "$_d/expected.txt" "$_d/actual.txt"
done
echo "Visual Basic: all checks passed"
