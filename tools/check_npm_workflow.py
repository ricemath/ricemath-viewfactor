"""Check the npm publish workflow (standard library only, no network).

Rules for a workflow file such as .github/workflows/npm.yml:
  1. A step that runs `npm publish` without `--dry-run` runs only for a tag
     (its step or its job has `if:` with `github.ref_type == 'tag'`).
  2. The job of a real publish has `environment: npm`.
  3. Every `tags:` pattern is `npm-v*`.
  4. The file has the tag/version check: the tag must equal `npm-v$version`
     from wasm/js/package.json.
  5. Every `uses:` line pins its action by a 40-character lowercase sha.

Usage:
  python3 -I tools/check_npm_workflow.py FILE   check one workflow file
  python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys

TAG_PATTERN = "npm-v*"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PUBLISH = re.compile(r"\bnpm publish\b")
TAGS = re.compile(r"^\s*tags:")
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
STEP = re.compile(r"^      - ")
JOB_IF_TAG = re.compile(r"^    if:.*github\.ref_type == 'tag'")
ENVIRONMENT_NPM = re.compile(r"^    environment:\s*npm\s*$")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
LOCAL_PREFIXES = ("./", "docker://")


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings for the text of one workflow file."""
    lines = text.splitlines()
    errors: list[str] = []
    jobs_at = next((i for i, line in enumerate(lines) if line == "jobs:"), None)
    if jobs_at is None:
        return [f"{name}: no jobs: key"]
    job_starts = [i for i in range(jobs_at + 1, len(lines)) if JOB.match(lines[i])]

    def job_span(index: int) -> tuple[int, int]:
        start = max(s for s in job_starts if s <= index)
        later = [s for s in job_starts if s > start]
        return start, (later[0] if later else len(lines))

    for index, line in enumerate(lines):
        if PUBLISH.search(line) and "--dry-run" not in line:
            number = index + 1
            start, end = job_span(index)
            step = max(
                (k for k in range(start, index + 1) if STEP.match(lines[k])),
                default=start,
            )
            step_gated = any(
                "if:" in lines[k] and "github.ref_type == 'tag'" in lines[k]
                for k in range(step, index)
            )
            job_gated = any(JOB_IF_TAG.match(lines[k]) for k in range(start, end))
            if not (step_gated or job_gated):
                errors.append(
                    f"{name}:{number}: npm publish without --dry-run can run on "
                    "workflow_dispatch; gate it with if: github.ref_type == 'tag'"
                )
            if not any(ENVIRONMENT_NPM.match(lines[k]) for k in range(start, end)):
                errors.append(
                    f"{name}:{number}: the publish job has no environment: npm"
                )

    tag_lines = [i for i, line in enumerate(lines) if TAGS.match(line)]
    if not tag_lines:
        errors.append(f"{name}: no tags: pattern; the tag pattern must be npm-v*")
    for i in tag_lines:
        if TAG_PATTERN not in lines[i]:
            errors.append(f"{name}:{i + 1}: tag pattern is not npm-v*")

    if not any("package.json" in line for line in lines) or not any(
        "npm-v$version" in line for line in lines
    ):
        errors.append(
            f"{name}: tag/version check is missing: the tag must equal "
            "npm-v + the version of wasm/js/package.json"
        )

    for index, line in enumerate(lines):
        match = USES.match(line)
        if not match:
            continue
        action = match.group(1)
        if action.startswith(LOCAL_PREFIXES) or "@" not in action:
            continue
        ref = action.split("@", 1)[1]
        if not FULL_SHA.match(ref):
            errors.append(
                f"{name}:{index + 1}: {action} is not pinned by a 40-character sha"
            )
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: check the tag
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          [ "$TAG" = "npm-v$version" ]
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: publish with provenance
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test() -> int:
    """Run one good file and one bad file for each rule; return 1 on a mismatch."""
    cases = [
        ("good file", GOOD, None),
        (
            "publish can run on workflow_dispatch",
            GOOD.replace(
                "npm publish --dry-run --access public", "npm publish --access public"
            ),
            "can run on workflow_dispatch",
        ),
        (
            "publish job has no environment",
            GOOD.replace("    environment: npm\n", ""),
            "no environment: npm",
        ),
        (
            "tag pattern is not npm-v*",
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern is not npm-v*",
        ),
        (
            "tag/version check is missing",
            GOOD.replace('"npm-v$version"', '"v$version"'),
            "tag/version check is missing",
        ),
        (
            "action is not pinned by a sha",
            GOOD.replace(
                "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
                "actions/checkout@v4",
            ),
            "not pinned by a 40-character sha",
        ),
    ]
    failed = 0
    for label, text, expected in cases:
        errors = check_text("self-test", text)
        if expected is None:
            ok = not errors
        else:
            ok = any(expected in error for error in errors)
        if not ok:
            failed += 1
            print(f"self-test FAILED: {label}: {errors}", file=sys.stderr)
    if failed:
        return 1
    print("self-test OK")
    return 0


def main(argv: list[str]) -> int:
    """Check one file, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = pathlib.Path(argv[0])
    errors = check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
