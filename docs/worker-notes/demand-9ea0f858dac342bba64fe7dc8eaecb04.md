Implement the C release workflow and archive documentation within the assigned file set.
Read the project plan, gate, C package metadata, header, and current workflows first.
Start with offline Rust checks that detect unsafe release triggers and unpinned actions.
Validate the change with focused tests and the declared project gate; do not publish.
- 2026-12-14T18:32:19Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/c_release_workflow.rs, docs/worker-notes/demand-9ea0f858dac342bba64fe7dc8eaecb04.md.
The three offline checks failed before implementation as required. Added native builds, normalized archives, per-archive transport checksums, tag-only release upload, and archive docs; use current macOS runners because the existing gate rejects retired runners.
Focused tests pass, including mutations for removed pins and manual release guards. The first gate found a core-versus-std lint in test return types; fixed it without lint exceptions and simplified Windows compiler setup quoting.
The gate passed workflow policies, formatting, clippy, fixture integrity, and lint-standard checks. Local execution compiled and ran both staged Linux library forms and verified the first archive; repeatability validation and the full gate are still running.
Both Linux archives passed smoke linking and checksum checks. Their payloads matched, but snapshot commits advanced HEAD between repeatability runs; bind archive time to GITHUB_SHA and rerun with one fixed commit.
Fixed-commit Linux packaging now produces byte-identical archives across two runs; staged shared/static smoke programs, normalized contents, and both checksum files pass. The gate passed all workspace tests, including the three new checks, and continues through no_std and language bindings.
Executed the release validation shell offline: both v and c-v tag versions pass; a version mismatch and a corrupt transport checksum fail. Focused tests pass on the latest workflow, and the gate has passed no_std tests, docs, and the C99 smoke suite.
C documentation examples still pass against static and shared libraries. The gate is now running Go analysis; no further implementation changes are needed. Native macOS and MSVC workflow execution must occur on GitHub runners.
The gate stopped at Staticcheck because its default cache is read-only in this sandbox. Rerun the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/ so analysis tools can write caches.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The gate rerun remains active with writable local caches; waiting for the remaining existing language and platform checks without changing repository policy.
The rerun passed through Excel and XLL compilation/lint, then Wine hit a read-only XDG_RUNTIME_DIR under /run/user/1000. Run the unchanged gate again with a private mode-700 runtime directory and caches under target/.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
The gate is running with writable cache and runtime directories under target/; no implementation or gate-policy changes are needed while existing checks repeat.
- 2026-12-14T18:54:47Z launcher: no commit for 60 s; 1468 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-9ea0f858dac342bba64fe7dc8eaecb04.md.
Direct Wine harness execution also fails when XDG_RUNTIME_DIR is unset and TMPDIR points inside target/: wineserver still requires the read-only /run/user/1000/wine directory. The sandbox prevents this existing test from running; do not change the gate or host directories to bypass it.
All requested workflow, documentation, and regression-test code is complete. New tests, clippy, Linux staging/linking, archive contents/repeatability, version rejection, and checksum rejection pass. Full gate passes through XLL compilation/lint and is blocked only at its Wine UDF harness by the sandbox runtime directory; no publishing action was performed.
