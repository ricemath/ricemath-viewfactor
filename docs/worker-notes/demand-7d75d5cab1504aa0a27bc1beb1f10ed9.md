I will inspect the existing Python number-form implementation and the reported refurb failure.
I will keep the approved task scope and preserve the existing numeric API behavior.
I will run focused Python, generator, and lint checks, leaving the full gate to the factory.
The implementation and generated metadata already exist; targeted refurb reports no findings. I am checking all changed Python sources and the numeric tests before choosing a fix.
Refurb 2.3.1 passes all 15 changed Python files with exit 0; its documented output formats are text and github, not JSON. Ruff, formatting, generator freshness, lint-standard checks and public type completeness pass; package tests and Rust lint checks are running.
