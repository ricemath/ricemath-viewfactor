I will improve the Python package page while preserving accurate existing material.
I will read the package API and shared page text, then document every public function.
I will add executable page checks, update only the named metadata fields, and run the gate.
Added failing tests for all function sections, exact shared wording, page framing, links and every example output. The shared wording source covers 26 of the 45 public functions; the remaining sections will use the repository specifications.
- 2026-12-14T00:21:56Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: docs/worker-notes/demand-dd28a55b24b74a21a5da74daa9e69f2f.md, python/tests/test_readme.py.
- 2026-12-14T00:22:57Z launcher: no commit for 60 s; 245 s elapsed. Files changed so far: docs/worker-notes/demand-dd28a55b24b74a21a5da74daa9e69f2f.md, python/tests/test_readme.py.
Confirmed the new coverage tests fail on the original page. Wrote 45 sections and generated all 48 output blocks by executing their Python examples; updated package description, search terms, supported-version classifiers and project URLs.
The focused README suite passed: 143 tests in 11.15 seconds. Corrected test lint and formatting issues and started the full project gate; reviewing coordinate conventions and error guidance while it runs.
