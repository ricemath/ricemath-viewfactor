# Release 0.1.0 checklist

This historical checklist concerns the original 26-function release in PLAN.md.
Later implemented specs and C, WebAssembly, Python and Go bindings are present.
The independent check covers the original scope plus 19 additions; cone/frustum,
polygon and other later APIs are separate additions. See [the verification
audit](sverif/report.md) for that scope and unavailable upstream verification.
Historical commands below do not establish current publication status.

## crates.io package

### Gate step

The step `crates.io package: file list and size` of `tools/gate.sh` printed on this tree:

```text
crates.io package: 95 files, archive 207761 bytes
```

### Extra paths of the `include` list

The list in `Cargo.toml` holds the paths of the task plus the paths below. Each one is read by a
test or is the target of a Markdown link that a test follows. The tuple `EXTRA` of the gate step
holds the same paths.

| Path | Test that reads it |
| --- | --- |
| `/PLAN.md` | `tests/doc_examples.rs` `readme_and_guide_links_resolve` (link in `README.md` and `docs/guide/index.md`) |
| `/docs/guide/**` | `tests/doc_examples.rs` (reads `docs/guide/index.md` and each guide page; guide links) |
| `/docs/c-api.md`, `/docs/excel.md`, `/docs/excel-xll.md`, `/docs/go.md`, `/docs/matlab.md`, `/docs/perl.md`, `/docs/python.md`, `/docs/wasm.md` | `tests/doc_examples.rs` `readme_and_guide_links_resolve` (links in `README.md`) |
| `/docs/metadata.toml` | `tests/doc_examples.rs` (reads it next to `Cargo.toml`) |
| `/docs/validation-report.json` | `tests/validation_report.rs` `validation_report_matches`; links in `README.md` and the guide |
| `/tools/gate.sh` | `tests/lint_gate.rs` (`include_str!("../tools/gate.sh")`) |
| `/tools/oracle/README.md` | `tests/oracle_density.rs` (`include_str!("../tools/oracle/README.md")`) |

Because `tools/gate.sh` is an allowed extra path, the node test for a not-allowed path uses
`tools/oracle/gen_fixtures.py` and `go/go.mod` as the extra paths.

### Proof run (once, not a gate step)

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.90s``
- `cargo test --offline` in the packed folder `package/ricemath-viewfactor-0.1.0/`, last line:
  `all doctests ran in 0.57s; merged doctests compilation took 0.51s` (all test results `ok`,
  0 failed).
  The work session could not make a folder outside the repository (its sandbox refused it), so
  the tests ran in the packed folder under the cargo target folder
  (`cargo test --offline --manifest-path target/package/ricemath-viewfactor-0.1.0/Cargo.toml`).
  That folder holds only the packed files, so a test that reads a file outside the package fails
  there too. The owner can repeat the copy to a temporary folder outside the repository.

### Trusted publishing (owner steps)

1. Remove `publish = false` from `Cargo.toml` (the job `check` runs `cargo package --locked`,
   which fails while it is set), and publish the first version by hand.
2. crates.io: the crate settings of `ricemath-viewfactor`, section Trusted Publishing: add
   repository `ricemath/ricemath-viewfactor-rust`, workflow `release.yml`, environment `crates-io`.
3. GitHub: repository settings, Environments: make the environment `crates-io` with required
   reviewers.
4. Later versions: push a tag `v<version>` that equals the version of `Cargo.toml`. The workflow
   `release.yml` publishes nothing for a version that is on crates.io.
