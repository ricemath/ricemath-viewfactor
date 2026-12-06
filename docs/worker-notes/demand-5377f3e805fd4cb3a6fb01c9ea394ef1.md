Will inspect the repository plan and remaining Go lint sites for Refactory 4.
Will keep arithmetic order and public signatures unchanged and limit caller edits to approved renames.
Will reduce cleared baseline entries and run focused Go tests followed by tools/gate.sh.
Initial inspection: Go baseline entries are already absent; checking remaining unsuppressed findings with the standard configuration before editing.
Renamed private exp_m1/ln_1p wrappers and only their approved callers; removed obsolete naming suppressions. Full-standard lint initially collided with an active linter and will be rerun sequentially.
Focused pure-Go tests started; gate has passed Rust clippy, fixture integrity, and lint baseline checks so far. Linter cache moved to /tmp because the default cache is read-only.
Full lint standard configuration reports 0 issues; focused pure-Go suite passed in 0.182s. Other requested fixes were already present. Baseline has no Go entries to lower. Cgo race tests and full gate are running.
