Implement the XLL documentation and its harness contract within the named paths.
Write the document check first and show that missing documentation fails.
Document every registered function, unsigned installation, and checked examples.
Run focused checks, mutation checks, and the project gate; leave commits to the launcher.
Verified the current checkout; CodeGraph has no indexed symbols, so inspected the named files directly. The gate includes replay.c through harness.c; use the same approach for docs.c.
Wrote docs.c before the guide and connected it through harness.c. It calls exported UDFs, checks all registered function table rows, and reports the first differing example line. Building the focused Wine harness next.
Built the windows-gnu library and fixture results. An initial shell extraction of gate commands failed; explicit gate-equivalent compiler commands are now running with all warning flags.
