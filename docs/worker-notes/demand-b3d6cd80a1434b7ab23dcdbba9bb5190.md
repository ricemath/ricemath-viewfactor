# Worker notes: VIEWF-README-FOR-RUST-USERS

Plan: rewrite README.md for crates.io users (intro, Install, Example, guides, tables,
Other languages, Citations and licence). Remove factory-progress text and publish-state lines.
Add tests/readme_for_users.rs that checks headings and forbidden strings.
Keep the README example in sync with tests/doc_examples.rs. Run tools/gate.sh.

- Read README.md; start rewrite.
- README had no factory-progress block; removed publish-state and path-install lines.
- doc_examples.rs had two README heading checks with old names ("What you can compute",
  "Install and compute rectangle view factors") before Install. The task order needs new names,
  so I changed only those heading strings; the copied example block is unchanged.
- Wasm and C are not "binding over the C library"; wrote accurate wording, kept the Status line form.
- Focused tests pass (readme_for_users, doc_examples, release). Running tools/gate.sh next.
- docs/worker-notes/commit-msg.txt was snapshot by the launcher by mistake; removed it with git rm.
- First gate run failed on cargo fmt in tests/readme_for_users.rs; ran cargo fmt; gate run 2 started.
