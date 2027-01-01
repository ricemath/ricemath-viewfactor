I will inspect the repository rules and retained independent-verification followups.
I will reproduce the reported documentation ordering failure before changing its text.
I will make the smallest repair consistent with the existing uncertainty documentation contract.
I will run focused tests and relevant checks; the full gate is reserved for factory validation.
Reproduced docs_uncertainty::plain_call_comes_first: the scope paragraph mentions uncertainty before its section; the other two tests pass. I will relocate that scope note and retain the assertion.
Moved the Python scope note into the uncertainty section and recorded the retained finding in followups plus a changelog part. User-text and page checks pass; focused mw-test validation is running.
The mw-test wrapper selected no Rust tests and passed unsupported --collect-only to Cargo; direct focused Cargo commands pass docs_uncertainty (3) and sverif (12). doc_examples needs the gate's generated bibliography prerequisite; I will generate it and rerun that target.
Completed: all 29 focused Rust tests pass after the gate's bibliography generation; page, user-text, bibliography, joined-parts and diff checks pass. The unchanged ordering test failed before the repair and passes now. Full-gate validation remains with the factory as instructed.
