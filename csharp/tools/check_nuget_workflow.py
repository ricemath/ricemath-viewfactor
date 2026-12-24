"""Check the NuGet workflow (standard library only, no network).

Rules for .github/workflows/nuget.yml:
  1. Every `tags:` pattern is `v*`.
  2. Every line that runs `dotnet nuget push` is in a job with `environment: nuget` and
     with a job `if:` that holds `github.ref_type == 'tag'`.
  3. Every `uses:` line pins its action by a 40-character lowercase sha.
  4. No `uses:` line names a workflow or action of the organisation `ricemath/`.

Usage:
  python3 -I csharp/tools/check_nuget_workflow.py FILE
  python3 -I csharp/tools/check_nuget_workflow.py --self-test
"""

import importlib.util
import pathlib
import re
import sys

USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
TAG_LINE = re.compile(r"^\s*tags:\s*\[\s*'v\*'\s*\]\s*$")


def push_errors(name: str, lines: list[str], starts: list[int]) -> list[str]:
    """Return the errors for each push line that is not tag-gated in an nuget environment."""
    errors: list[str] = []
    for index, line in enumerate(lines):
        if "dotnet nuget push" not in line:
            continue
        start = max((s for s in starts if s <= index), default=0)
        end = min((s for s in starts if s > start), default=len(lines))
        job = lines[start:end]
        if not any(re.match(r"^    environment:\s*nuget\s*$", t) for t in job):
            errors.append(
                f"{name}:{index + 1}: the publish job has no environment: nuget"
            )
        if not any(
            re.match(r"^    if:", t) and "github.ref_type == 'tag'" in t for t in job
        ):
            errors.append(f"{name}:{index + 1}: the publish job can run without a tag")
    return errors


def use_errors(name: str, lines: list[str]) -> list[str]:
    """Return the errors for each uses: line that is not pinned or names ricemath/."""
    errors: list[str] = []
    for index, line in enumerate(lines):
        match = USES.match(line)
        if not match:
            continue
        action = match.group(1)
        if action.startswith("ricemath/"):
            errors.append(f"{name}:{index + 1}: uses: names a ricemath/ workflow")
        if action.startswith(("./", "docker://")):
            continue
        ref = action.split("@", 1)[1] if "@" in action else ""
        if not FULL_SHA.match(ref):
            errors.append(f"{name}:{index + 1}: {action} is not pinned by a full sha")
    return errors


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings for the text of one workflow file."""
    lines = text.splitlines()
    errors: list[str] = []
    tag_lines = [i for i, line in enumerate(lines) if re.match(r"^\s*tags:", line)]
    if not tag_lines:
        errors.append(f"{name}: no tags: pattern; the pattern must be v*")
    errors.extend(
        f"{name}:{i + 1}: tag pattern is not v*"
        for i in tag_lines
        if not TAG_LINE.match(lines[i])
    )
    starts = [i for i, line in enumerate(lines) if JOB.match(line)]
    return errors + push_errors(name, lines, starts) + use_errors(name, lines)


GOOD = """name: nuget
on:
  push:
    tags: ['v*']
  workflow_dispatch:
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
  publish:
    needs: build
    if: github.ref_type == 'tag'
    runs-on: ubuntu-24.04
    environment: nuget
    steps:
      - run: dotnet nuget push x.nupkg
"""


def self_test() -> int:
    """Run one good file and one bad file for each rule; return 1 on a mismatch."""
    sha = "3d3c42e5aac5ba805825da76410c181273ba90b1"
    cases = [
        ("good file", GOOD, None),
        ("tag pattern", GOOD.replace("'v*'", "'*'"), "tag pattern is not v*"),
        (
            "environment",
            GOOD.replace("environment: nuget", "environment: x"),
            "no environment",
        ),
        (
            "tag gate",
            GOOD.replace("if: github.ref_type == 'tag'", "if: true"),
            "without a tag",
        ),
        ("pin", GOOD.replace(sha, "v7"), "not pinned by a full sha"),
        (
            "own workflow",
            GOOD.replace("actions/checkout", "ricemath/x/.github/workflows/a.yml"),
            "names a ricemath/",
        ),
    ]
    failed = 0
    for label, text, expected in cases:
        errors = check_text("self-test", text)
        ok = not errors if expected is None else any(expected in e for e in errors)
        if not ok:
            failed += 1
            print(f"self-test FAILED: {label}: {errors}", file=sys.stderr)
    if not failed:
        print("self-test OK")
    return 1 if failed else 0


def run_shared_driver(argv: list[str]) -> int:
    """Run the shared driver of tools/check_npm_workflow.py with the NuGet rules."""
    shared_path = (
        pathlib.Path(__file__).resolve().parents[2] / "tools" / "check_npm_workflow.py"
    )
    spec = importlib.util.spec_from_file_location("check_npm_workflow", shared_path)
    if spec is None or spec.loader is None:
        message = f"cannot load {shared_path}"
        raise ImportError(message)  # noqa: TRY003 -- the message names the path
    shared = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(shared)
    shared.check_text = check_text
    shared.self_test = self_test
    return int(shared.main(argv))


if __name__ == "__main__":
    sys.exit(run_shared_driver(sys.argv[1:]))
